//! A measurement, not a check: how often `tarok-c1` announces trula or
//! kralji, as declarer's side and as opponent, how often the claim fails,
//! and the network's probability of the claim when it was made. Self-play,
//! all four seats the network; once drawing from the policy as the app does
//! (D188 A), once taking the most likely action.
//!
//! Run (cmd, from `src\bots`):
//!
//! ```text
//! cargo test --release --test claims_measure -- --ignored --nocapture
//! ```

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tarok_bots::arena::{Maker, play_seating};
use tarok_bots::net::{Model, NetBot, draw, probabilities, uniform};
use tarok_bots::{Bot, BotView, Choice, Key};
use tarok_engine::encode::N_ACTIONS;
use tarok_engine::{Action, Bonus, Phase};

const SEED: u64 = 37_000;
const DEALS: u64 = 3_000;

/// One claim: deal, seat, bonus and the network's probability of it.
#[derive(Clone, Copy, Debug)]
struct Claim {
    deal: u64,
    seat: u8,
    bonus: Bonus,
    pi: f64,
}

struct Logged {
    inner: NetBot,
    key: Key,
    greedy: bool,
    decisions: u64,
    log: Arc<Mutex<Vec<Claim>>>,
}

impl Bot for Logged {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let out = self.inner.outputs(view).expect("the network runs");
        let logits = &out[..N_ACTIONS];
        let p = probabilities(logits, view.legal());
        let slot = if self.greedy {
            p.iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .expect("a legal slot")
                .0
        } else {
            draw(
                logits,
                view.legal(),
                uniform(self.inner.stream(), self.decisions),
            )
        };
        self.decisions += 1;
        let action = Action::from_slot(slot).expect("a legal slot");
        if view.public().phase() == Phase::Announcements
            && let Action::Announce(bonus @ (Bonus::Trula | Bonus::Kralji)) = action
        {
            let pi = p.iter().find(|(s, _)| *s == slot).map_or(0.0, |x| x.1);
            self.log.lock().unwrap().push(Claim {
                deal: self.key.deal,
                seat: self.key.seat,
                bonus,
                pi,
            });
        }
        Choice { action, line: None }
    }
}

struct LoggedMaker {
    model: Arc<Model>,
    greedy: bool,
    log: Arc<Mutex<Vec<Claim>>>,
}

impl Maker for LoggedMaker {
    fn name(&self) -> String {
        "net-logged".into()
    }
    fn make(&self, key: Key) -> Box<dyn Bot> {
        Box::new(Logged {
            inner: NetBot::new(Arc::clone(&self.model), key),
            key,
            greedy: self.greedy,
            decisions: 0,
            log: Arc::clone(&self.log),
        })
    }
}

fn run(model: &Arc<Model>, greedy: bool) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let maker = LoggedMaker {
        model: Arc::clone(model),
        greedy,
        log: Arc::clone(&log),
    };
    // [side][bonus]: claims, failed; side 0 = declarer's side, 1 = opponent.
    let mut counts = [[[0u64; 2]; 2]; 2];
    let mut pis: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
    let mut normal = 0u64;
    let mut cost_to_declarers = 0i64;
    for d in 0..DEALS {
        let played = play_seating(SEED, d, 0, [&maker, &maker]).expect("legal play");
        let game = &played.game;
        let public = game.public();
        let Some(contract) = public.contract() else {
            continue;
        };
        if !contract.is_normal() {
            continue;
        }
        normal += 1;
        let declarer = public.declarer().expect("a declarer");
        let partner = game.full().partner();
        let score = game.score().expect("over");
        let claims: Vec<Claim> = log
            .lock()
            .unwrap()
            .iter()
            .copied()
            .filter(|c| c.deal == d)
            .collect();
        for c in claims {
            let ours = c.seat == declarer.index() as u8
                || partner.map(|p| p.index() as u8) == Some(c.seat);
            let side = usize::from(!ours);
            let b = usize::from(c.bonus == Bonus::Kralji);
            let part = match c.bonus {
                Bonus::Trula => score.parts(declarer).trula,
                _ => score.parts(declarer).kralji,
            };
            // The declarer's side writes plus for its own made claim and
            // for an opponent's failed one.
            let failed = if ours { part < 0 } else { part > 0 };
            counts[side][b][0] += 1;
            counts[side][b][1] += u64::from(failed);
            if !ours && failed {
                cost_to_declarers += i64::from(part);
                pis[b].push(c.pi);
            }
        }
    }
    let mode = if greedy {
        "most likely action"
    } else {
        "drawn from the policy (as the app)"
    };
    println!("tarok-c1 self-play, {mode}, seed {SEED}, {DEALS} deals, {normal} normal contracts");
    for (side, name) in [(0, "declarer's side"), (1, "opponent")] {
        for (b, bonus) in [(0, "trula"), (1, "kralji")] {
            let [n, f] = counts[side][b];
            println!("  {name:15} {bonus:6}: {n} claims, {f} failed");
        }
    }
    for (b, bonus) in [(0, "trula"), (1, "kralji")] {
        let mut v = pis[b].clone();
        v.sort_by(f64::total_cmp);
        if !v.is_empty() {
            let below = |x: f64| v.iter().filter(|&&p| p < x).count();
            println!(
                "  failed opponent {bonus}: π median {:.3}; under 0.01: {}, under 0.05: {}, under 0.2: {}, of {}",
                v[v.len() / 2],
                below(0.01),
                below(0.05),
                below(0.2),
                v.len()
            );
        }
    }
    println!("  points to the declarer's side from failed opponent claims: {cost_to_declarers}");
}

#[test]
#[ignore]
fn measure_claims_of_tarok_c1() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../models/tarok-c1/model.safetensors");
    let bytes = std::fs::read(&path).expect("the release");
    let model = Arc::new(Model::from_bytes(&bytes).expect("loads"));
    run(&model, false);
    run(&model, true);
}

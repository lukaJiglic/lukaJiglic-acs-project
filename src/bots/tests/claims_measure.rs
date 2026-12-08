//! A measurement, not a check: how often `tarok-c1` announces trula or
//! kralji, as declarer's side and as opponent, how often the claim fails,
//! and the network's probability of the claim when it was made. Self-play,
//! all four seats the network; drawing from the policy (D188 A), taking the
//! most likely action everywhere, and taking the most likely action before
//! the first card (spec 032, D204; the app's rule since spec 032).
//!
//! Run (cmd, from `src\bots`):
//!
//! ```text
//! cargo test --release --test claims_measure -- --ignored --nocapture
//! ```

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tarok_bots::arena::{Maker, play_seating};
use tarok_bots::net::{ChoiceRule, Model, NetBot, choose, probabilities, uniform};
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
    rule: ChoiceRule,
    decisions: u64,
    log: Arc<Mutex<Vec<Claim>>>,
}

impl Bot for Logged {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let out = self.inner.outputs(view).expect("the network runs");
        let logits = &out[..N_ACTIONS];
        let p = probabilities(logits, view.legal());
        let u = uniform(self.inner.stream(), self.decisions);
        let slot = choose(self.rule, view.public().phase(), logits, view.legal(), u);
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
    rule: ChoiceRule,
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
            rule: self.rule,
            decisions: 0,
            log: Arc::clone(&self.log),
        })
    }
}

fn run(model: &Arc<Model>, rule: ChoiceRule) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let maker = LoggedMaker {
        model: Arc::clone(model),
        rule,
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
    let mode = rule.name();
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
    // Spec 032, criterion 18: TAROK_CLAIMS_MODEL names another weight file
    // (the fine-tune's); without it, tarok-c1.
    let path = std::env::var_os("TAROK_CLAIMS_MODEL").map_or_else(
        || {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../models/tarok-c1/model.safetensors")
        },
        PathBuf::from,
    );
    println!("model: {}", path.display());
    let bytes = std::fs::read(&path).expect("the release");
    let model = Arc::new(Model::from_bytes(&bytes).expect("loads"));
    for rule in [
        ChoiceRule::Draw,
        ChoiceRule::LikelyEverywhere,
        ChoiceRule::LikelyBeforePlay,
    ] {
        run(&model, rule);
    }
}

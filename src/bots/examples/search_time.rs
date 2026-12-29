//! Where the time of one searched card goes: the draws, the playouts, the
//! belief network. `cargo run --release --example search_time -- MODEL BELIEF|- [RULE ...]`
//! Each RULE (`likely-512-0.5`, `exact-0.5-128-2`, ...) is timed as a whole.
use std::time::Instant;
use tarok_bots::net::{ChoiceRule, Model};
use tarok_bots::redraw::Redrawer;
use tarok_bots::search::{draw_stream, rule_playout};
use tarok_bots::{BotView, OneDecision};
use tarok_engine::{Deal, Game, Phase, Seat};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let model = Model::from_bytes(&std::fs::read(&a[0]).unwrap())
        .unwrap()
        .with_home_suits();
    let rules: Vec<ChoiceRule> = a
        .iter()
        .skip(2)
        .map(|r| ChoiceRule::from_name(r).unwrap_or_else(|| panic!("no rule {r}")))
        .collect();
    let mut by_rule = vec![Vec::new(); rules.len()];
    let model = match a.get(1).filter(|p| *p != "-") {
        Some(p) => model.with_belief(&std::fs::read(p).unwrap()).unwrap(),
        None => model,
    };
    let (mut n, mut t) = (0u32, [0f64; 4]);
    for d in 0..12u64 {
        let mut game = Game::new(&Deal::from_seed(4_409_005 + d), Seat::ALL[(d % 4) as usize]);
        let mut seats = Seat::ALL.map(|_| model.new_seat());
        while let Some(seat) = game.to_act() {
            let v = BotView::new(game.public(), game.private(seat), game.legal_actions());
            let s = Instant::now();
            let decision = OneDecision::cached(&model, &mut seats[seat.index()], &v).unwrap();
            let net = s.elapsed().as_secs_f64();
            if game.phase() == Phase::Play && v.legal().len() > 1 {
                n += 1;
                t[0] += net;
                let s = Instant::now();
                let mut r = Redrawer::from_view(v.public(), v.own());
                let games: Vec<Game> = (0..512u64)
                    .filter_map(|k| r.draw(draw_stream(d, k)).ok())
                    .map(|x| x.game)
                    .collect();
                t[1] += s.elapsed().as_secs_f64();
                let s = Instant::now();
                let mut sum = 0.0;
                for g in games.iter().take(128) {
                    for act in v.legal().iter() {
                        let mut g = g.clone();
                        g.apply(act).unwrap();
                        sum += rule_playout(&g, seat);
                    }
                }
                t[2] += s.elapsed().as_secs_f64();
                t[3] += sum;
                for (rule, times) in rules.iter().zip(&mut by_rule) {
                    let s = Instant::now();
                    std::hint::black_box(rule.card(&decision, &v));
                    times.push(1000.0 * s.elapsed().as_secs_f64());
                }
            }
            game.apply(decision.most_likely()).unwrap();
        }
    }
    let ms = |x: f64| 1000.0 * x / f64::from(n);
    println!(
        "{n} cards: network {:.2} ms, 512 draws {:.2} ms, playouts {:.2} ms ({:.0})",
        ms(t[0]),
        ms(t[1]),
        ms(t[2]),
        t[3]
    );
    for (rule, times) in rules.iter().zip(&mut by_rule) {
        times.sort_by(f64::total_cmp);
        let at = |q: f64| times[((times.len() - 1) as f64 * q) as usize];
        println!(
            "{:<22} median {:.2} ms, p95 {:.2} ms",
            rule.name(),
            at(0.5),
            at(0.95)
        );
    }
}

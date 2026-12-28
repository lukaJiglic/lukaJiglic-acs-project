//! What can be inferred about the hidden hands, and what it would be worth
//! (research note 08). A measurement, not part of the product.
//!
//! Deals are played by one network in all four seats. At sampled card
//! decisions the hidden cards are dealt again K times, exactly as the search
//! of spec 040 does. For every draw this writes where each hidden card lies,
//! what each legal card scores (finished by `rule-v0`, as in the app), and
//! the inputs the other seats would have read at each of their own earlier
//! decisions on that draw. A Python script asks the network how likely the
//! seats' real actions were on each draw, and weighs the draws by it.
//!
//! The true deal is written too. It is used only to judge.
//!
//! inference_probe MODEL DEALS SEED THREADS DRAWS PER_DEAL STYLE [fast] > stream
//! STYLE: `search` (the bot of the app before D384, here "the app"), `draw` (the policy at T = 1),
//! `strangers` (one seat plays as in the app, the other three are `rule-v0`)
//! or `guest` (one seat is `rule-v0`, the other three play as in the app).
//! Only the decisions of the seats that play as in the app are taken.
//! `fast` leaves out the values of the true deal finished by the network
//! (zeros in the file); they take most of the time.
use rayon::prelude::*;
use std::io::Write;
use std::sync::Arc;
use tarok_bots::arena::deal_of;
use tarok_bots::decision_loss::model_finish;
use tarok_bots::labels::role;
use tarok_bots::net::{observe_for, uniform};
use tarok_bots::one_decision::{possible_partners, reading_order};
use tarok_bots::play_choice::{choose_card, points_card, view_stream};
use tarok_bots::redraw::{Redrawer, hidden_from_view};
use tarok_bots::search::{draw_stream, rule_playout};
use tarok_bots::{Bot, BotView, Model, OneDecision, RuleBot};
use tarok_engine::encode::inference::knowledge_views;
use tarok_engine::{Action, Card, Deal, Game, Phase, Rules, Seat};

#[derive(Default)]
struct Out(Vec<u8>);
impl Out {
    fn u8s(&mut self, v: &[u8]) {
        self.0.extend_from_slice(v);
    }
    fn u32s(&mut self, v: &[u32]) {
        v.iter()
            .for_each(|x| self.0.extend_from_slice(&x.to_le_bytes()));
    }
    fn f32s(&mut self, v: &[f32]) {
        v.iter()
            .for_each(|x| self.0.extend_from_slice(&x.to_le_bytes()));
    }
}

/// The inputs of the other seats' decisions.
#[derive(Default)]
struct Seen {
    draw: Vec<u8>, // u16
    group: Vec<u8>,
    length: Vec<u8>,
    slot: Vec<u8>,
    phase: Vec<u8>,
    rule: Vec<u8>,
    mask: Vec<u8>,  // 20 bytes each
    nnz: Vec<u8>,   // u16
    index: Vec<u8>, // u16
    value: Vec<u8>, // f32
    n: u32,
    /// (seat, order), tokens, length of the longest.
    groups: Vec<((u8, usize), Vec<i16>, usize)>,
}

fn rel(me: Seat, s: Seat) -> u8 {
    ((s.index() + 4 - me.index()) % 4) as u8
}

/// Replays `actions` on `deal` and keeps what every seat but `me` read.
fn watch(
    model: &Model,
    deal: &Deal,
    like: &Game,
    actions: &[Action],
    me: Seat,
    draw: u16,
    seen: &mut Seen,
) {
    let p = like.public();
    let mut g = Game::with_rules(deal, p.dealer(), p.radelci(), p.rules());
    for &action in actions {
        let s = g.to_act().unwrap();
        let v = BotView::new(g.public(), g.private(s), g.legal_actions());
        if s != me && v.legal().len() > 1 && g.phase() != Phase::KingCall {
            let order = reading_order(model, &v).unwrap();
            let o = observe_for(
                model.rules(),
                g.public(),
                g.private(s),
                g.legal_actions(),
                order,
            );
            let key = (rel(me, s), order.index());
            let at = seen
                .groups
                .iter()
                .position(|x| x.0 == key)
                .unwrap_or_else(|| {
                    seen.groups.push((key, Vec::new(), 0));
                    seen.groups.len() - 1
                });
            if o.n_tokens > seen.groups[at].2 {
                seen.groups[at].1 = o.tokens[..o.n_tokens * 5].to_vec();
                seen.groups[at].2 = o.n_tokens;
            }
            seen.draw.extend_from_slice(&draw.to_le_bytes());
            seen.group.push(at as u8);
            seen.length.push(o.n_tokens as u8);
            seen.slot.push(order.slot(action.slot()) as u8);
            seen.phase.push(match g.phase() {
                Phase::Bidding | Phase::ContractChoice => 0,
                Phase::TalonPick | Phase::Discard => 1,
                Phase::Announcements => 2,
                _ => 3,
            });
            seen.rule
                .push(u8::from(RuleBot::new().act(&v).action == action));
            let mut mask = [0u8; 20];
            for (i, &m) in o.mask.iter().enumerate() {
                mask[i / 8] |= u8::from(m) << (i % 8);
            }
            seen.mask.extend_from_slice(&mask);
            let mut nnz = 0u16;
            for (i, &x) in o.state.iter().enumerate() {
                if x != 0.0 {
                    nnz += 1;
                    seen.index.extend_from_slice(&(i as u16).to_le_bytes());
                    seen.value.extend_from_slice(&x.to_le_bytes());
                }
            }
            seen.nnz.extend_from_slice(&nnz.to_le_bytes());
            seen.n += 1;
        }
        g.apply(action).unwrap();
    }
}

fn place(g: &Game, me: Seat, c: Card) -> u8 {
    Seat::ALL
        .into_iter()
        .find(|&s| s != me && g.full().hand(s).contains(c))
        .map_or(0, |s| rel(me, s))
}

fn record(
    model: &Arc<Model>,
    start: &Deal,
    g: &Game,
    x: &OneDecision,
    d: u64,
    k: usize,
    fast: bool,
) -> Vec<u8> {
    let me = g.to_act().unwrap();
    let v = BotView::new(g.public(), g.private(me), g.legal_actions());
    let policy = x.probabilities();
    let actions: Vec<Action> = policy.iter().map(|p| p.0).collect();
    let hidden: Vec<Card> = hidden_from_view(g.public(), g.private(me)).iter().collect();
    let known = knowledge_views(g.public(), g.private(me));
    let i_declare = g.public().declarer() == Some(me);
    let mut seen = Seen::default();
    let mut places = Vec::new();
    let mut values = vec![Vec::new(); actions.len()];
    let mut redrawer = Redrawer::from_view(g.public(), g.private(me));
    let (mut made, mut tries) = (0usize, 0u64);
    while made < k && tries < 4 * k as u64 {
        let r = redrawer.draw(draw_stream(view_stream(&v), tries));
        tries += 1;
        let Ok(r) = r else { continue };
        for (i, &a) in actions.iter().enumerate() {
            let mut h = r.game.clone();
            h.apply(a).unwrap();
            values[i].push(rule_playout(&h, me) as f32);
        }
        places.extend(hidden.iter().map(|&c| place(&r.game, me, c)));
        let played: Vec<Action> = r.game.full().actions().collect();
        watch(model, &r.deal, g, &played, me, made as u16, &mut seen);
        made += 1;
    }
    let played: Vec<Action> = g.full().actions().collect();
    watch(model, start, g, &played, me, made as u16, &mut seen);
    let after = |a: Action| {
        let mut h = g.clone();
        h.apply(a).unwrap();
        h
    };
    let points = points_card(&v).map(Action::Play);
    let best = x.most_likely();
    let called = g.public().called_king().map_or(255, |c| c.index());
    let mut o = Out::default();
    o.u32s(&[
        d as u32,
        g.public().tricks().len() as u32 + 1,
        g.public().current_trick().len() as u32,
        u32::from(role(g, me)),
        actions.len() as u32,
        hidden.len() as u32,
        made as u32,
        points.map_or(255, |p| {
            actions.iter().position(|&a| a == p).unwrap() as u32
        }),
        actions.iter().position(|&a| a == best).unwrap() as u32,
        u32::from(called),
        u32::from(g.public().called_king_played()),
        g.public().declarer().map_or(255, |s| u32::from(rel(me, s))),
        g.public()
            .contract()
            .map_or(255, |c| Action::Bid(c).slot() as u32),
        Seat::ALL
            .into_iter()
            .find(|&s| s != me && g.public().declarer() != Some(s) && role(g, s) == 1)
            .map_or(255, |s| u32::from(rel(me, s))),
        seen.n,
        seen.groups.len() as u32,
        (seen.index.len() / 2) as u32,
        g.public().events().len() as u32,
    ]);
    o.u8s(&actions.iter().map(|a| a.slot() as u8).collect::<Vec<_>>());
    o.f32s(&policy.iter().map(|p| p.1 as f32).collect::<Vec<_>>());
    o.u8s(&hidden.iter().map(|c| c.index()).collect::<Vec<_>>());
    o.u8s(&hidden.iter().map(|&c| place(g, me, c)).collect::<Vec<_>>());
    // Bit 0 to 3: the places of the state's certain facts; bit 4: unseen (F4).
    o.u8s(
        &hidden
            .iter()
            .map(|&c| {
                let mut b = 0u8;
                for s in Seat::ALL {
                    if s != me && !known.cannot_hold[s.index()].contains(c) {
                        b |= 1 << rel(me, s);
                    }
                }
                let low = !c.is_tarok() && !tarok_engine::talon::NEVER_DISCARDED.contains(c);
                b | u8::from(!i_declare && low) | u8::from(known.unseen.contains(c)) << 4
            })
            .collect::<Vec<_>>(),
    );
    o.u8s(&places);
    let out = x.outputs();
    o.f32s(&out[330..334]);
    o.f32s(&out[334..550]);
    o.u8s(&possible_partners(g.public(), g.private(me)).map(u8::from));
    values.iter().for_each(|v| o.f32s(v));
    o.f32s(
        &actions
            .iter()
            .map(|&a| rule_playout(&after(a), me) as f32)
            .collect::<Vec<_>>(),
    );
    o.f32s(
        &actions
            .iter()
            .map(|&a| {
                if fast {
                    0.0
                } else {
                    model_finish(model, &after(a), me) as f32
                }
            })
            .collect::<Vec<_>>(),
    );
    // The public events: event id, seat, trick, position.
    let seen_me = tarok_bots::net::observe_views(g.public(), g.private(me), v.legal());
    for t in seen_me.tokens.chunks(5).take(g.public().events().len()) {
        o.u8s(&(t[0] as u16).to_le_bytes());
        o.u8s(&[t[1] as u8, t[2] as u8, t[3] as u8]);
    }
    for (key, tokens, n) in &seen.groups {
        o.u32s(&[u32::from(key.0), *n as u32]);
        tokens.iter().for_each(|t| o.u8s(&t.to_le_bytes()));
    }
    for part in [
        &seen.draw,
        &seen.group,
        &seen.length,
        &seen.slot,
        &seen.phase,
        &seen.rule,
        &seen.mask,
        &seen.nnz,
        &seen.index,
        &seen.value,
    ] {
        o.u8s(part);
    }
    let mut whole = (o.0.len() as u32).to_le_bytes().to_vec();
    whole.extend_from_slice(&o.0);
    whole
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let model = Arc::new(
        Model::from_bytes(&std::fs::read(&a[1]).unwrap())
            .unwrap()
            .with_home_suits(),
    );
    let n = |i: usize| a[i].parse::<u64>().unwrap();
    let (deals, seed, threads, k, per_deal) = (n(2), n(3), n(4) as usize, n(5) as usize, n(6));
    let strangers = a[7] == "strangers";
    let fast = a.get(8).is_some_and(|x| x == "fast");
    let guest = a[7] == "guest";
    let search = a[7] == "search" || strangers || guest;
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
        .unwrap();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut d = 0;
    while d < deals {
        let to = deals.min(d + 2 * threads as u64);
        let parts: Vec<Vec<u8>> = (d..to)
            .into_par_iter()
            .map(|d| {
                let (deal_seed, deal, dealer) = deal_of(seed, d);
                let mut g = Game::with_rules(&deal, dealer, [0; 4], Rules::DEFAULT);
                let mut caches: Vec<_> = (0..4).map(|_| model.new_seat()).collect();
                let mut spots: Vec<(Game, OneDecision)> = Vec::new();
                let mut step = 0;
                while let Some(s) = g.to_act() {
                    let v = BotView::new(g.public(), g.private(s), g.legal_actions());
                    let x = OneDecision::cached(&model, &mut caches[s.index()], &v).unwrap();
                    let mine = (!strangers && !guest) || (s.index() as u64 == d % 4) == strangers;
                    let act = if !mine {
                        RuleBot::new().act(&v).action
                    } else if search {
                        choose_card(&x, &v).map_or(x.most_likely(), |c| c.action)
                    } else {
                        x.pick(|l, legal| {
                            tarok_bots::net::draw(
                                l,
                                legal,
                                uniform(draw_stream(deal_seed, 0x0D12), step),
                            )
                        })
                    };
                    step += 1;
                    if mine
                        && g.phase() == Phase::Play
                        && g.legal_actions().len() > 1
                        && g.public().declarer().is_some()
                    {
                        spots.push((g.clone(), x));
                    }
                    g.apply(act).unwrap();
                }
                // `per_deal` of them at random, in the order of play.
                let mut order: Vec<usize> = (0..spots.len()).collect();
                order.sort_by_key(|&i| draw_stream(deal_seed, 0x0800 + i as u64));
                order.truncate(per_deal as usize);
                order.sort_unstable();
                order
                    .into_iter()
                    .flat_map(|i| record(&model, &deal, &spots[i].0, &spots[i].1, d, k, fast))
                    .collect()
            })
            .collect();
        for p in parts {
            out.write_all(&p).unwrap();
        }
        out.flush().unwrap();
        d = to;
    }
}

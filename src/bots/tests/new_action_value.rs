//! Spec 037 part 1, criterion 10: the decision-value tool. Written from
//! the criterion: a seeded run gives the same file twice, and a planted
//! model that always bids odprti berač (here on random hands, which lose
//! it) gets a negative mean.

use std::sync::Arc;
use std::time::Duration;

use tarok_bots::new_action_value::{
    Limits, ModelPlayer, NewAction, Player, Setup, report, report_in, run, run_in, summary,
    summary_of,
};
use tarok_bots::{Bot, BotView, Choice, Model};
use tarok_engine::{Action, BidEvent, Contract, Game, Phase, Rules, Seat};

fn model() -> Arc<Model> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/tarok-c2/model.safetensors"
    );
    Arc::new(Model::from_bytes(&std::fs::read(path).expect("the release model")).expect("a model"))
}

const ODPRTI: Action = Action::Bid(Contract::OdprtiBerac);

/// The model, but the first bid of each deal is odprti berač, and the seat
/// that made it keeps it at the contract choice (the model of tarok-c2
/// may not take slot 10 itself, spec 036 reading 16). Only the first bid:
/// a plant at every turn would also bid it in the other action's playout,
/// and in all four seats.
struct Planted(ModelPlayer);

struct PlantedBot(Box<dyn Bot>);

/// The plant acts: on the deal's first bid, and for the seat whose first
/// bid was odprti berač.
fn planted(bids: &[BidEvent], seat: Seat) -> bool {
    match bids.first() {
        None => true,
        Some(b) => b.seat == seat && b.bid == Some(Contract::OdprtiBerac),
    }
}

impl Bot for PlantedBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        // The model sees every decision, so its cache stays whole.
        let own = self.0.act(view);
        if planted(view.public().bids(), view.own().seat()) && view.legal().contains(ODPRTI) {
            Choice {
                action: ODPRTI,
                line: None,
            }
        } else {
            own
        }
    }
}

impl Player for Planted {
    fn bot(&self, deal: u64, seat: Seat) -> Box<dyn Bot> {
        Box::new(PlantedBot(self.0.bot(deal, seat)))
    }

    fn ranking(&self, deal: u64, game: &Game, seat: Seat) -> Vec<Action> {
        let mut r = self.0.ranking(deal, game, seat);
        let first = planted(game.public().bids(), seat);
        if let Some(i) = r.iter().position(|&a| a == ODPRTI && first) {
            let a = r.remove(i);
            r.insert(0, a);
        }
        r
    }
}

fn limits() -> Limits {
    Limits {
        per_action: 24,
        max_deals: 24,
        cap: Duration::from_secs(3600),
        batch: 8,
    }
}

#[test]
fn c10_a_seeded_run_gives_the_same_file_twice() {
    let p = Planted(ModelPlayer(model()));
    let a = serde_json::to_string_pretty(&report(&p, "planted", 37_010, limits())).unwrap();
    let b = serde_json::to_string_pretty(&report(&p, "planted", 37_010, limits())).unwrap();
    assert_eq!(a, b);
    let other = serde_json::to_string_pretty(&report(&p, "planted", 37_011, limits())).unwrap();
    assert_ne!(a, other, "another seed gives other deals");
}

#[test]
fn c10_a_planted_always_odprti_berac_model_gets_a_negative_mean() {
    let p = Planted(ModelPlayer(model()));
    let r = run(&p, 37_012, limits());
    assert_eq!(summary(&r.valued, NewAction::OdprtiBerac).0, 24);
    // The planted decision is the auction's first bid. The contract choice
    // that follows it is planted too, so the model keeps the contract; its
    // other action there is valat, which the summary keeps apart.
    let (n, mean, lo, hi) = summary_of(&r.valued, &|d| !d.at_choice);
    eprintln!("{n} bids, mean {mean:+.1}, 95% [{lo:+.1}, {hi:+.1}]");
    assert!(n >= 10, "{n} bids");
    assert!(mean < 0.0 && hi < 0.0, "mean {mean} [{lo}, {hi}]");
    // Every decision is the model's own bid of odprti berač, and the other
    // action is another legal one.
    for v in &r.valued {
        assert_eq!(v.decision.new, NewAction::OdprtiBerac);
        assert_ne!(v.other, ODPRTI);
        assert!(v.decision.game.legal_actions().contains(v.other));
    }
}

/// The model of tarok-c2 never takes slots 10 and 89 (spec 036,
/// reading 16): the tool finds no decisions and says so.
#[test]
fn c10_the_unswitched_model_takes_neither_new_action() {
    let r = run(
        &ModelPlayer(model()),
        37_013,
        Limits {
            max_deals: 8,
            ..limits()
        },
    );
    assert_eq!(r.deals, 8);
    assert!(r.valued.is_empty());
    let (n, mean, _, _) = summary(&r.valued, NewAction::Raise);
    assert_eq!(n, 0);
    assert!(mean.is_nan());
}

const BERAC: Action = Action::Bid(Contract::Berac);

/// The model, but the deal's first bid is berač, kept at the contract
/// choice.
struct BidsBerac(ModelPlayer);

struct BidsBeracBot(Box<dyn Bot>);

fn bids_berac(bids: &[BidEvent], seat: Seat) -> bool {
    match bids.first() {
        None => true,
        Some(b) => b.seat == seat && b.bid == Some(Contract::Berac),
    }
}

impl Bot for BidsBeracBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let own = self.0.act(view);
        let plant = bids_berac(view.public().bids(), view.own().seat());
        if plant && view.legal().contains(BERAC) {
            Choice {
                action: BERAC,
                line: None,
            }
        } else {
            own
        }
    }
}

impl Player for BidsBerac {
    fn bot(&self, deal: u64, seat: Seat) -> Box<dyn Bot> {
        Box::new(BidsBeracBot(self.0.bot(deal, seat)))
    }

    fn ranking(&self, deal: u64, game: &Game, seat: Seat) -> Vec<Action> {
        self.0.ranking(deal, game, seat)
    }
}

/// Spec 039, criterion 3a: any contract's bid under any rules, one decision
/// per deal and seat; berač on random hands loses; a seeded run repeats.
#[test]
fn s39_c3a_a_contract_bid_is_valued_once_per_deal() {
    let p = BidsBerac(ModelPlayer(model()));
    let setup = Setup::bid(Contract::Berac, Rules::DEFAULT);
    let r = run_in(&p, &setup, 39_012, limits());
    let berac = NewAction::Bid(Contract::Berac);
    let (n, mean, _, hi) = summary(&r.valued, berac);
    assert!(n >= 20, "{n} bids");
    assert!(mean < 0.0 && hi < 0.0, "mean {mean}, upper end {hi}");
    let mut seen = std::collections::HashSet::new();
    for v in &r.valued {
        assert!(seen.insert((v.decision.deal, v.decision.seat.index())));
        assert_eq!(v.decision.game.phase(), Phase::Bidding);
        assert_eq!(v.decision.game.public().rules(), Rules::DEFAULT);
        assert_ne!(v.other, BERAC);
    }
    let file = || report_in(&p, &setup, "planted", 39_012, limits());
    let a = file();
    assert_eq!(a, file());
    assert_eq!(a["per_action"].as_object().expect("rows").len(), 1);
    assert_eq!(a["per_action"]["Berac"]["count"], n);
    assert_eq!(a["rules"], Rules::DEFAULT.to_string());
}

/// Without a bid the file is that of spec 037: the same keys, no rules.
#[test]
fn s39_c3a_the_old_file_keeps_its_form() {
    let p = Planted(ModelPlayer(model()));
    let f = report(&p, "planted", 37_010, limits());
    assert_eq!(f["spec"], "037 criterion 10");
    assert!(f.get("rules").is_none());
    assert_eq!(f["per_action"].as_object().expect("rows").len(), 4);
}

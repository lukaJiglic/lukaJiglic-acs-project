//! Spec 050, criteria 1 to 3 and 8 (native half): a single deal stands
//! beside the session. It has its own cards, dealer, radelci and rules, and
//! may begin with moves already made.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::Model;
use tarok_engine::{Deal, Rules, Seat};
use tarok_wasm::parity::Picker;
use tarok_wasm::{
    AgentDeal, Level, LoadedModel, Session, SessionError, SingleDeal, Snapshot, TableError, USER,
    daily_deal,
};

fn loaded() -> LoadedModel {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    let model = Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }));
    LoadedModel {
        model,
        name: "tarok-c6".into(),
        sha256: "of the test".into(),
    }
}

fn single(cards: u64, level: Level) -> SingleDeal {
    SingleDeal {
        cards,
        dealer: Seat::ALL[(cards % 4) as usize],
        radelci: [0, 1, 0, 2],
        level,
        temperature: 0,
        rules: Rules::DEFAULT,
        moves: Vec::new(),
    }
}

/// Plays until `n` actions are taken or the deal ends; the user picks.
fn play(s: &mut Session, pick: &mut Picker, n: usize) {
    while !s.table().is_over() && s.table().actions().len() < n {
        if s.table().to_act() == Some(USER) {
            let legal = s.table().legal();
            s.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
}

/// Goes on with the user's moves of `all`; the bots choose for themselves.
fn follow(s: &mut Session, all: &[u16]) {
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let k = s.table().actions().len();
            s.apply_user(all[k]).unwrap();
        } else {
            s.bot_step().unwrap();
        }
    }
}

#[test]
fn c1_a_single_deal_has_the_cards_dealer_radelci_and_rules_it_was_given() {
    for seed in 0..50u64 {
        let mut start = single(seed * 977 + 3, Level::Rules);
        start.rules = Rules::preset("majority").unwrap();
        let s = Session::single(start.clone(), None).unwrap();
        assert!(s.is_single());
        assert_eq!(s.table().dealer(), start.dealer);
        assert_eq!(s.table().radelci(), start.radelci);
        assert_eq!(s.rules(), start.rules);
        assert_eq!(s.level(), Level::Rules);
        let deal = Deal::from_seed(start.cards);
        for seat in Seat::ALL {
            assert_eq!(s.table().game().private(seat).hand(), deal.hand(seat));
        }
    }
}

#[test]
fn c1_the_record_names_the_cards_and_a_single_deal_from_it_is_the_same_deal() {
    let mut pick = Picker::new(5);
    let mut s = Session::single(single(4711, Level::Rules), None).unwrap();
    play(&mut s, &mut pick, usize::MAX);
    let record = s.table().result().unwrap().record;
    assert!(record.contains("\"4711\""), "{record}");
    // And from a session: the record's seed is that of the cards.
    let mut whole = Session::new(99, Level::Rules);
    play(&mut whole, &mut pick, usize::MAX);
    let result = whole.table().result().unwrap();
    let parsed = tarok_engine::record::Record::from_json(&result.record).unwrap();
    let mut start = single(parsed.seed.parse().unwrap(), Level::Rules);
    start.dealer = whole.table().dealer();
    start.radelci = [0; 4];
    start.moves = whole.table().actions();
    let again = Session::single(start, None).unwrap();
    assert!(again.table().is_over());
    assert_eq!(again.table().result().unwrap(), result);
}

/// Reading 3: after the moves already made the bots go on as they did in the
/// deal itself, as they know no more than their seat. The rule bot and the
/// agent at its strongest step draw nothing, so the deal ends the same.
#[test]
fn c1_after_moves_already_made_the_bots_play_on_from_what_their_seat_knows() {
    for (level, deals) in [(Level::Rules, 60u64), (Level::Net, 1)] {
        for seed in 0..deals {
            let mut pick = Picker::new(seed);
            let start = single(seed * 31 + 7, level);
            let mut s = Session::single(start.clone(), Some(loaded())).unwrap();
            play(&mut s, &mut pick, usize::MAX);
            let all = s.table().actions();
            // The agent's search takes seconds a deal here: one cut is enough.
            let cuts = [all.len() / 2, 1, all.len() / 3, all.len() - 5];
            let cuts = if level == Level::Net {
                &cuts[..1]
            } else {
                &cuts
            };
            for &cut in cuts {
                let mut from = start.clone();
                from.moves = all[..cut].to_vec();
                let mut w = Session::single(from, Some(loaded())).unwrap();
                assert_eq!(w.table().actions(), all[..cut]);
                follow(&mut w, &all);
                assert_eq!(w.table().actions(), all, "{level:?} {seed} cut {cut}");
            }
        }
    }
}

/// The moves already made need not be what the bots would do.
#[test]
fn c1_the_moves_already_made_are_not_asked_of_the_bots() {
    let mut pick = Picker::new(8);
    let mut s = Session::single(single(12, Level::Random), None).unwrap();
    play(&mut s, &mut pick, 30);
    let mut from = single(12, Level::Rules);
    from.moves = s.table().actions();
    let mut w = Session::single(from, None).unwrap();
    play(&mut w, &mut pick, usize::MAX);
    assert!(w.table().is_over());
}

#[test]
fn c1_an_illegal_move_in_the_list_is_refused_and_nothing_starts() {
    let mut s = Session::single(single(12, Level::Rules), None).unwrap();
    play(&mut s, &mut Picker::new(1), 20);
    let mut from = single(12, Level::Rules);
    from.moves = s.table().actions();
    from.moves[10] = 159;
    assert!(matches!(
        Session::single(from.clone(), None),
        Err(SessionError::Table(TableError::ReplayIllegal {
            index: 10,
            slot: 159
        }))
    ));
    // More moves than the deal has.
    play(&mut s, &mut Picker::new(1), usize::MAX);
    from.moves = s.table().actions();
    let n = from.moves.len();
    from.moves.push(0);
    assert!(matches!(
        Session::single(from, None),
        Err(SessionError::Table(TableError::ReplayIllegal { index, .. })) if index == n
    ));
}

#[test]
fn c1_a_net_deal_needs_the_model_and_a_known_temperature() {
    assert!(matches!(
        Session::single(single(1, Level::Net), None),
        Err(SessionError::NoModel)
    ));
    let mut hot = single(1, Level::Net);
    hot.temperature = 1001;
    assert!(matches!(
        Session::single(hot, Some(loaded())),
        Err(SessionError::Temperature(1001))
    ));
}

#[test]
fn c1_there_is_no_next_deal_and_no_radelc_is_settled() {
    let mut s = Session::single(single(3, Level::Rules), None).unwrap();
    assert_eq!(s.next_deal(), Err(SessionError::Single));
    play(&mut s, &mut Picker::new(3), usize::MAX);
    assert_eq!(s.next_deal(), Err(SessionError::Single));
    let entries = s.table().result().unwrap().entries;
    let end = s.end().unwrap();
    assert_eq!(end.penalty, [0; 4]);
    assert_eq!(end.totals, entries);
    assert_eq!(s.rows().len(), 1);
}

/// Criteria 1 and 3: at every point of the deal, with and without moves
/// already made, the snapshot restores to the same state and plays on alike.
#[test]
fn c1_c3_a_snapshot_restores_at_any_point() {
    for (level, seeds) in [(Level::Random, 12u64), (Level::Rules, 12), (Level::Net, 2)] {
        for seed in 0..seeds {
            for forced in [0usize, 9, 25] {
                let mut start = single(seed + 100, level);
                // The step that draws: its stream must be rebuilt, and it is quick.
                start.temperature = 100;
                if forced > 0 {
                    let mut first = Session::single(start.clone(), Some(loaded())).unwrap();
                    play(&mut first, &mut Picker::new(seed + 50), forced);
                    start.moves = first.table().actions();
                }
                let mut pick = Picker::new(seed);
                let mut s = Session::single(start, Some(loaded())).unwrap();
                for n in [forced, forced + 4, 40, usize::MAX] {
                    play(&mut s, &mut pick, n);
                    s.book();
                    let snap = s.snapshot();
                    let back = Snapshot::from_json(&snap.to_json()).unwrap();
                    assert_eq!(back, snap);
                    let r = Session::restore_with(&back, Some(&loaded())).unwrap();
                    assert!(r.is_single());
                    assert_eq!(r.snapshot(), snap);
                    assert_eq!(r.table().view().to_json(), s.table().view().to_json());
                    assert_eq!(r.table().result(), s.table().result());
                    // Goes on alike: the bots' own state is rebuilt.
                    let (mut a, mut b) = (Picker::new(77), Picker::new(77));
                    let mut one = Session::restore_with(&back, Some(&loaded())).unwrap();
                    let mut two = r;
                    play(&mut one, &mut a, usize::MAX);
                    play(&mut two, &mut b, usize::MAX);
                    assert_eq!(one.table().actions(), two.table().actions());
                }
            }
        }
    }
}

#[test]
fn a_session_of_deals_writes_the_snapshot_it_always_wrote() {
    let s = Session::new(42, Level::Rules);
    assert!(!s.is_single());
    assert!(!s.snapshot().to_json().contains("single"));
}

#[test]
fn a_changed_snapshot_of_a_single_deal_is_refused() {
    let mut s = Session::single(single(5, Level::Rules), None).unwrap();
    play(&mut s, &mut Picker::new(2), 20);
    let good = s.snapshot();
    let mut second = good.clone();
    second.current.deal = 2;
    let mut longer = good.clone();
    longer.single.as_mut().unwrap().forced = 21;
    let mut session = good.clone();
    session.single = None;
    for bad in [second, longer, session] {
        assert!(matches!(
            Session::restore(&bad),
            Err(SessionError::Snapshot(_))
        ));
    }
}

/// Criterion 8, reading 5: the agent in the user's seat, on the same cards
/// against the same bots.
#[test]
fn c8_the_agent_plays_the_users_seat_on_the_same_cards() {
    let start = single(2026, Level::Rules);
    let mut a = AgentDeal::new(&start, loaded()).unwrap();
    assert_eq!(a.entries(), None);
    let mut steps = 0;
    while !a.step().unwrap() {
        steps += 1;
        assert!(steps < 200);
    }
    let entries = a.entries().unwrap();
    // The same twice.
    let mut b = AgentDeal::new(&start, loaded()).unwrap();
    while !b.step().unwrap() {}
    assert_eq!(b.entries(), Some(entries));
    // The deal: a user who makes the agent's moves writes the same.
    let mut s = Session::single(start, None).unwrap();
    follow(&mut s, &a.actions());
    assert_eq!(s.table().actions(), a.actions());
    assert_eq!(s.table().result().unwrap().entries, entries);
}

/// Criterion 7: a date is a deal, the same everywhere. The numbers are
/// written down: a change of the rule would give two devices two deals.
#[test]
fn c7_a_date_gives_one_deal() {
    assert_eq!(daily_deal(20261228), daily_deal(20261228));
    let all: Vec<_> = (20261201..=20261231).map(daily_deal).collect();
    for (k, a) in all.iter().enumerate() {
        assert!(all[..k].iter().all(|b| a.0 != b.0));
    }
    assert!(Seat::ALL.iter().all(|s| all.iter().any(|d| d.1 == *s)));
    assert_eq!(daily_deal(20270111), DEMO_DAY);
}
const DEMO_DAY: (u64, Seat) = (5296485275081766670, Seat::ALL[3]);

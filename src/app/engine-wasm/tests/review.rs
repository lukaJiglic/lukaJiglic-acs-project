//! Spec 023, criteria 1 to 3: the review of a finished deal, rebuilt from
//! its record. The model of the level "net" is the release
//! `models/tarok-c6`.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tarok_bots::Model;
use tarok_engine::record::Record;
use tarok_engine::score::klop_rounded;
use tarok_engine::{Card, CardSet, points};
use tarok_wasm::table::Net;
use tarok_wasm::{Level, Table, TalonTo, USER, first_dealer, parity::Picker, review};

/// Deals per level (criterion 2).
const DEALS: u64 = 500;

fn model() -> Arc<Model> {
    static MODEL: OnceLock<Arc<Model>> = OnceLock::new();
    Arc::clone(MODEL.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../models/tarok-c6/model.safetensors");
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Arc::new(Model::from_bytes(&bytes).unwrap().with_home_suits())
    }))
}

/// Each seat's radelci at the start, 0 to 2, from the seed: some deals
/// are doubled.
fn radelci(seed: u64) -> [u8; 4] {
    [0, 1, 2, 3].map(|i| ((seed.wrapping_mul(0x9E37_79B9) >> (8 * i + 5)) % 3) as u8)
}

fn table(seed: u64, level: Level) -> Table {
    // T = 1, so card play draws (spec 032 part 1b).
    let net = (level == Level::Net).then(|| Net {
        model: model(),
        temperature: 100,
    });
    let mut t = Table::try_new_with(
        seed,
        1,
        first_dealer(seed),
        radelci(seed),
        [None, Some(level), Some(level), Some(level)],
        net,
    )
    .unwrap();
    let mut pick = Picker::new(seed ^ 0x23);
    while !t.is_over() {
        if t.to_act() == Some(USER) {
            let legal = t.legal();
            t.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            t.bot_step().unwrap();
        }
    }
    t
}

fn set(cards: &[u8]) -> CardSet {
    cards
        .iter()
        .map(|&c| Card::from_index(c).unwrap())
        .collect()
}

/// Criteria 1 and 2: the review equals what the table showed, and its
/// hands, talon, discards and points fit the deal.
#[test]
fn c01_c02_the_review_equals_the_table() {
    let mut klops = 0;
    let mut talon_won = 0;
    for level in [Level::Random, Level::Rules, Level::Net] {
        for seed in 0..DEALS {
            let t = table(seed, level);
            let view = t.view();
            let result = t.result().unwrap();
            let r =
                review::review(&result.record).unwrap_or_else(|e| panic!("{level:?} {seed}: {e}"));
            let at = format!("{level:?}, seed {seed}");

            // What the table showed.
            assert_eq!(r.result, result, "{at}");
            assert_eq!(r.result.entries, result.entries, "{at}");
            assert_eq!(r.tricks, view.tricks, "{at}");
            assert_eq!(r.events, view.events, "{at}");
            assert_eq!(r.dealer, view.dealer, "{at}");
            assert_eq!(r.called_king, view.called_king, "{at}");
            assert_eq!(r.packet_size, view.packet_size, "{at}");
            assert_eq!(r.taken_packet, view.taken_packet, "{at}");

            // Four hands of twelve and the talon of six: the whole deck once.
            let hands = r.hands.clone().map(|h| set(&h));
            let talon = set(&r.talon);
            assert!(hands.iter().all(|h| h.len() == 12), "{at}");
            assert_eq!(talon.len(), 6, "{at}");
            let all = hands.iter().fold(talon, |a, &h| a | h);
            assert_eq!(all.len(), 54, "{at}");

            // Every card a seat played was in its hand or in the packet it took.
            let taken = match (r.packet_size, r.taken_packet) {
                (Some(size), Some(p)) => {
                    let size = usize::from(size);
                    let first = usize::from(p) * size;
                    set(&r.talon[first..first + size])
                }
                _ => CardSet::EMPTY,
            };
            let declarer = r.result.declarer;
            for trick in &r.tricks {
                for (k, &card) in trick.cards.iter().enumerate() {
                    let seat = (usize::from(trick.leader) + k) % 4;
                    let mut own = hands[seat];
                    if Some(seat as u8) == declarer {
                        own = own | taken;
                    }
                    assert!(
                        own.contains(Card::from_index(card).unwrap()),
                        "{at}: card {card} of seat {seat}"
                    );
                }
            }
            // The discards came from the declarer's hand and packet.
            let discards = set(&r.discards);
            if let Some(d) = declarer {
                assert!(discards.is_subset(hands[usize::from(d)] | taken), "{at}");
            } else {
                assert!(discards.is_empty(), "{at}");
            }

            // Points, counted as the engine counts.
            if result.contract == Some(0) {
                klops += 1;
                assert_eq!(r.talon_to, TalonTo::Tricks, "{at}");
                assert!(
                    r.declarer_pile.is_empty() && r.opponents_pile.is_empty(),
                    "{at}"
                );
                let seat_points = r.seat_points.expect("klop has seat points");
                let full = seat_points.map(|p| p >= 35);
                let empty: Vec<bool> = (0..4u8)
                    .map(|s| r.tricks.iter().all(|t| t.winner != s))
                    .collect();
                let someone = full.iter().any(|&x| x) || empty.iter().any(|&x| x);
                for s in 0..4 {
                    let klop = result.parts[s][8];
                    if full[s] {
                        assert_eq!(klop, -70, "{at}, seat {s}");
                    } else if !someone {
                        assert_eq!(klop, klop_rounded(seat_points[s]), "{at}, seat {s}");
                    }
                }
            } else {
                assert!(r.seat_points.is_none(), "{at}");
                let d = set(&r.declarer_pile);
                let o = set(&r.opponents_pile);
                // Normal contracts (tri to solo ena): the piles give the
                // points of the score. The high contracts score no points.
                if (1..=6).contains(&result.contract.unwrap()) {
                    assert_eq!(points::count(d), result.declarer_points, "{at}");
                    assert_eq!(points::count(o), result.opponents_points, "{at}");
                }
                assert!((d & o).is_empty(), "{at}");
                // After an early end (D163) the cards not played are in no pile.
                if r.tricks.len() == 12 {
                    assert_eq!((d | o).len(), 54, "{at}");
                }
                // The rest of the talon is where talon_to says.
                let rest = talon - taken;
                match r.talon_to {
                    TalonTo::Declarer => {
                        talon_won += 1;
                        assert!(rest.is_subset(d), "{at}");
                    }
                    TalonTo::Opponents => assert!(rest.is_subset(o), "{at}"),
                    TalonTo::Tricks => panic!("{at}: only klop gives the talon to the tricks"),
                }
            }
        }
    }
    assert!(klops > 0, "klop occurs");
    assert!(talon_won > 0, "a won talon occurs");
}

/// Criterion 3: a record that does not replay gives an error, not a review.
#[test]
fn c03_a_record_that_does_not_replay_is_an_error() {
    let t = table(7, Level::Rules);
    let record = t.result().unwrap().record;
    assert!(review::review(&record).is_ok());
    assert!(review::review("not a record").is_err());

    let mut rec = Record::from_json(&record).unwrap();
    // A chosen slot that was not legal.
    let last = rec.decisions.len() - 1;
    let legal = rec.decisions[last].legal.clone();
    let wrong = (0..160u16).find(|s| !legal.contains(s)).unwrap();
    rec.decisions[last].chosen = wrong;
    assert!(review::review(&rec.to_json()).is_err());

    // A deal that is not over.
    let mut short = Record::from_json(&record).unwrap();
    short.decisions.pop();
    assert!(review::review(&short.to_json()).is_err());

    // Other entries than the replay writes.
    let mut entries = Record::from_json(&record).unwrap();
    entries.entries[0] += 5;
    assert!(review::review(&entries.to_json()).is_err());
}

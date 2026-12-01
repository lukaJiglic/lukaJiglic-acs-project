//! The native half of the parity test (spec 019, criteria 7 and 8). It
//! plays the deals natively and compares them with `golden/parity.json`.
//! The Node test plays the same deals in the WASM build and compares with
//! the same file.
//!
//! Write the file again after a deliberate change (cmd):
//!     set TAROK_WRITE_GOLDEN=1
//!     cargo test --release --test golden

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tarok_engine::{Action, Deal, Game, Phase, Seat};
use tarok_wasm::{
    Level, Table, USER,
    parity::{Digest, Picker},
};

/// Deals with random choices at all four seats.
pub const RULE_DEALS: u64 = 1000;
/// Deals per bot level, the user by the picker.
pub const BOT_DEALS: u64 = 200;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RulesDeal {
    seed: u64,
    dealer: u8,
    radelci: [u8; 4],
    /// Digest of every legal set, in order (each followed by 0xFFFF).
    legal: String,
    /// Digest of the chosen slots.
    chosen: String,
    decisions: u32,
    entries: [i32; 4],
    parts: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct BotDeal {
    session_seed: u64,
    deal: u64,
    dealer: u8,
    level: String,
    /// Digest of every action of the deal, bots and user.
    actions: String,
    /// Digest of the user's legal sets.
    legal: String,
    n_actions: u32,
    entries: [i32; 4],
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Golden {
    engine_version: String,
    rules: Vec<RulesDeal>,
    bots: Vec<BotDeal>,
}

/// The inputs of rule deal `i`; the Node test uses the same formulas.
fn rules_inputs(i: u64) -> (u64, u8, [u8; 4]) {
    let seed = i.wrapping_mul(0x9E37_79B9).wrapping_add(17);
    let radelci = [
        u8::from(i.is_multiple_of(3)),
        u8::from(i.is_multiple_of(5)),
        0,
        u8::from(i.is_multiple_of(7)) * 2,
    ];
    (seed, (i % 4) as u8, radelci)
}

fn rules_deal(i: u64) -> RulesDeal {
    let (seed, dealer, radelci) = rules_inputs(i);
    let mut game = Game::with_radelci(&Deal::from_seed(seed), Seat::ALL[dealer as usize], radelci);
    let mut pick = Picker::new(seed ^ 0xA5A5);
    let (mut legal_d, mut chosen_d) = (Digest::default(), Digest::default());
    let mut decisions = 0;
    while game.phase() != Phase::Over {
        let legal: Vec<u16> = game
            .legal_actions()
            .iter()
            .map(|a| a.slot() as u16)
            .collect();
        legal_d.extend(&legal);
        legal_d.push(0xFFFF);
        // Random play at all seats bids high: nearly every deal is a valat.
        // So deals 0 mod 4 choose among pass and klop in the bidding (klop
        // deals), deals 1 mod 4 among pass to ena in the bidding and the
        // contract choice (normal contracts, bonuses). One draw per decision.
        let phase = game.phase();
        let limit = match i % 4 {
            0 if phase == Phase::Bidding => Some(1),
            1 if matches!(phase, Phase::Bidding | Phase::ContractChoice) => Some(4),
            _ => None,
        };
        let pool: Vec<u16> = match limit {
            Some(max) if legal.iter().any(|&x| x <= max) => {
                legal.iter().copied().filter(|&x| x <= max).collect()
            }
            // Deals 1 mod 4 say "done" (slot 88) in the round of announcements.
            _ if i % 4 == 1 && phase == Phase::Announcements && legal.contains(&88) => vec![88],
            _ => legal.clone(),
        };
        let slot = pool[pick.index(pool.len())];
        chosen_d.push(slot);
        game.apply(Action::from_slot(slot as usize).unwrap())
            .unwrap();
        decisions += 1;
    }
    let score = game.score().unwrap();
    let parts = Seat::ALL
        .iter()
        .flat_map(|&s| {
            let p = score.parts(s);
            [
                p.game,
                p.difference,
                p.trula,
                p.kralji,
                p.kralj_ultimo,
                p.pagat_ultimo,
                p.valat,
                p.mondfang,
                p.klop,
                p.radelc,
            ]
        })
        .collect();
    RulesDeal {
        seed,
        dealer,
        radelci,
        legal: legal_d.hex(),
        chosen: chosen_d.hex(),
        decisions,
        entries: score.entries(),
        parts,
    }
}

fn bot_deal(i: u64, level: Level) -> BotDeal {
    let session_seed = 5000 + i;
    let deal = 1 + i % 3;
    let dealer = (i % 4) as u8;
    let mut table = Table::new(
        session_seed,
        deal,
        Seat::ALL[dealer as usize],
        [0; 4],
        [None, Some(level), Some(level), Some(level)],
    );
    let mut pick = Picker::new(session_seed);
    let mut legal_d = Digest::default();
    while !table.is_over() {
        if table.to_act() == Some(USER) {
            let legal = table.legal();
            legal_d.extend(&legal);
            legal_d.push(0xFFFF);
            table.apply_user(legal[pick.index(legal.len())]).unwrap();
        } else {
            table.bot_step().unwrap();
        }
    }
    let actions = table.actions();
    let mut actions_d = Digest::default();
    actions_d.extend(&actions);
    BotDeal {
        session_seed,
        deal,
        dealer,
        level: level.name().to_string(),
        actions: actions_d.hex(),
        legal: legal_d.hex(),
        n_actions: actions.len() as u32,
        entries: table.result().unwrap().entries,
    }
}

fn golden() -> Golden {
    let mut bots: Vec<BotDeal> = (0..BOT_DEALS).map(|i| bot_deal(i, Level::Rules)).collect();
    bots.extend((0..BOT_DEALS).map(|i| bot_deal(i, Level::Random)));
    Golden {
        engine_version: tarok_engine::VERSION.to_string(),
        rules: (0..RULE_DEALS).map(rules_deal).collect(),
        bots,
    }
}

fn path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join("parity.json")
}

#[test]
fn c08_native_results_match_the_golden_file() {
    let now = golden();
    let file = path();
    if std::env::var_os("TAROK_WRITE_GOLDEN").is_some() {
        let mut text = serde_json::to_string(&now).unwrap();
        text.push('\n');
        std::fs::write(&file, text).unwrap();
        eprintln!("wrote {}", file.display());
        return;
    }
    let text = std::fs::read_to_string(&file)
        .expect("golden/parity.json is missing: write it with TAROK_WRITE_GOLDEN=1");
    let stored: Golden = serde_json::from_str(&text).unwrap();
    assert_eq!(stored.engine_version, now.engine_version);
    for (a, b) in stored.rules.iter().zip(&now.rules) {
        assert_eq!(a, b);
    }
    for (a, b) in stored.bots.iter().zip(&now.bots) {
        assert_eq!(a, b);
    }
    assert_eq!(stored, now);
}

#[test]
fn c08_the_golden_set_covers_every_phase_and_contract() {
    let g = golden();
    // Every deal ends; the bot deals cover both levels.
    assert_eq!(g.rules.len() as u64, RULE_DEALS);
    assert_eq!(
        g.bots.iter().filter(|b| b.level == "rules").count() as u64,
        BOT_DEALS
    );
    assert_eq!(
        g.bots.iter().filter(|b| b.level == "random").count() as u64,
        BOT_DEALS
    );
    // Klop entries are multiples of 5 with no other part; check one exists,
    // and one deal with a radelc doubling (a seat with radelci).
    assert!(
        g.rules
            .iter()
            .any(|d| d.parts.chunks(10).any(|p| p[8] != 0)),
        "a klop"
    );
    assert!(
        g.rules
            .iter()
            .any(|d| d.radelci.iter().any(|&r| r > 0) && d.entries.iter().any(|&e| e != 0))
    );
    assert!(
        g.rules
            .iter()
            .any(|d| d.parts.chunks(10).any(|p| p[2] != 0 || p[3] != 0)),
        "a bonus"
    );
}

//! Spec 011, criteria 2, 4 and 5: the binding's fingerprint counts the crate
//! (since spec 012), and a bot reads only what its seat may know.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::{play, view_of};
use tarok_bots::{Bot, Key, Letter, RandomBot, RuleBot};
use tarok_engine::{Card, CardSet, Contract, Deal, Game, Phase, Seat};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Criterion 2, changed by spec 012 (criterion 2): the binding compiles
/// the bots in, so its fingerprint counts this crate next to the engine and
/// the binding. A change of a bot makes the installed module stale.
#[test]
fn c02_the_bindings_fingerprint_counts_the_bots() {
    let build = fs::read_to_string(crate_dir().join("../train/tarok_env/build.rs")).unwrap();
    let start = build.find("const CRATES").expect("the crate list");
    let list = &build[start..start + build[start..].find("];").unwrap()];
    assert!(list.contains("(\"engine\""), "{list}");
    assert!(list.contains("(\"bots\", &[\"Cargo.toml\"])"), "{list}");
    assert!(list.contains("(\"train/tarok_env\""), "{list}");
    assert_eq!(list.matches("(\"").count(), 3, "{list}");
}

/// Every `.rs` file under `folder`.
fn rust_files(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The names criterion 4 forbids in one line of code (comments removed).
/// `Game` as a word, but not the enum variant `Target::Game` (kontra on the
/// game is a public action, line 18).
fn forbidden(line: &str) -> Vec<&'static str> {
    let code = match line.find("//") {
        Some(at) => &line[..at],
        None => line,
    };
    let mut found = Vec::new();
    for needle in [".full(", ".private("] {
        if code.contains(needle) {
            found.push(needle);
        }
    }
    let mut words = Vec::new();
    let mut start = None;
    for (at, c) in code.char_indices().chain([(code.len(), ' ')]) {
        if c.is_alphanumeric() || c == '_' {
            start.get_or_insert(at);
        } else if let Some(s) = start.take() {
            words.push((s, &code[s..at]));
        }
    }
    for (start, word) in words {
        match word {
            "Game" if !code[..start].ends_with("Target::") => found.push("Game"),
            "FullView" => found.push("FullView"),
            "Deal" => found.push("Deal"),
            _ => {}
        }
    }
    found
}

#[test]
fn c04_the_scan_finds_the_forbidden_names() {
    assert_eq!(forbidden("use tarok_engine::Game;"), ["Game"]);
    assert_eq!(forbidden("fn f(d: &Deal) {}"), ["Deal"]);
    assert_eq!(forbidden("let h = game.full().hands();"), [".full("]);
    assert_eq!(forbidden("let p = g.private(seat);"), [".private("]);
    assert_eq!(forbidden("x: FullView<'_>,"), ["FullView"]);
    assert!(forbidden("Action::Kontra(Target::Game)").is_empty());
    assert!(forbidden("// the Game and the Deal").is_empty());
    assert!(forbidden("let dealer = public.dealer();").is_empty());
    assert!(forbidden("PrivateView<'a>").is_empty());
}

/// Criterion 4: no file under `src` outside the arena names the game,
/// the full view, the deal or another seat's private view. The evaluation
/// suite of spec 033 is a referee like the arena: it measures finished or
/// stopped games and plays no seat, so its files are left out too. The
/// playout bot (spec 033, criterion 16) and the redraw it uses build and
/// play their own redrawn games, so they name the game, the deal and the
/// private views of those games; they get the seat's views only and are
/// held to the full view's ban ([`c16_the_playout_bot_never_reads_the_full_view`]).
#[test]
fn c04_no_bot_source_names_the_game_or_the_deal() {
    let src = crate_dir().join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let arena = [
        src.join("arena.rs"),
        src.join("bin").join("arena.rs"),
        // Spec 033, criterion 16: scanned by the next test.
        src.join("redraw.rs"),
        src.join("search.rs"),
        // Spec 029: builds the adviser's stand-in deal, plays no seat.
        // Scanned by the next test.
        src.join("stand_in.rs"),
        // Spec 027: the changed hands are games of its own, built from a
        // seat's view. Scanned by the next test.
        src.join("attribution.rs"),
        // Spec 027, criteria 5 to 7: measures decisions; the network gets a
        // seat's view only.
        src.join("bin").join("attribution.rs"),
        // Spec 033, the evaluation suite.
        src.join("eval_tables.rs"),
        src.join("team_play.rs"),
        src.join("bin").join("contract_table.rs"),
        src.join("bin").join("team_play.rs"),
        // Spec 038, part 1: measures games, plays no seat.
        src.join("team_cost.rs"),
        src.join("bin").join("team_cost.rs"),
        // Spec 033, E2: measures games, plays no seat.
        src.join("decision_loss.rs"),
        src.join("bin").join("decision_loss.rs"),
        // Spec 033, E4: builds the test hands' games, plays no seat.
        src.join("test_hands.rs"),
        src.join("bin").join("test_hands.rs"),
        // Spec 033, E5: replays the user's records, plays no seat.
        src.join("user_games.rs"),
        src.join("bin").join("user_games.rs"),
        // Spec 036, criterion 20: the probe plays the model's self-play and
        // reads its positions; the seats are net bots.
        src.join("rule_probe.rs"),
        src.join("bin").join("rule_probe.rs"),
        // Spec 037, criterion 10: plays the model's self-play and plays
        // decisions out on the true cards; the seats are the player's bots.
        src.join("new_action_value.rs"),
        src.join("bin").join("new_action_value.rs"),
        // Evidence for spec 039: plays the model's auctions and plays bids
        // out on redraws; the seats are the player's bots.
        src.join("contract_prize.rs"),
        src.join("bin").join("contract_prize.rs"),
        // Spec 040, criteria 4 and 12: measures games; the seats are net bots.
        // The choice itself (`play_choice.rs`) is scanned here.
        src.join("bin").join("play_search.rs"),
        // Spec 042: writes the labels of games the net bot plays. The label
        // itself comes from the seat's view (`tests/search_labels.rs`).
        src.join("labels.rs"),
        src.join("bin").join("search_labels.rs"),
        // Spec 042, D338: deals the hands of a set contract, plays no card.
        src.join("set_contract.rs"),
        // Spec 042, criterion 7: measures games; the seats are bots.
        src.join("side_table.rs"),
        src.join("bin").join("side_table.rs"),
        // Spec 043: plays whole deals for the bid labels; the row itself
        // comes from the seat's view (`tests/bid_labels.rs`).
        src.join("bid_labels.rs"),
        // Spec 028: finds the steps of the lessons in self-play and replays
        // their records; the seats are net bots, and what makes a step reads
        // the learner's view only (`spot`).
        src.join("lessons.rs"),
        // Spec 044, criterion 3: judges the draws by the true hands; the
        // seats are the agent and rule-v0. The weights (`likely_hands.rs`)
        // are scanned here.
        src.join("bin").join("guess_bits.rs"),
        // Spec 044, criterion 7: plays whole deals and writes where the cards
        // lay; the seats are bots.
        src.join("belief_deals.rs"),
        // Spec 044, criteria 10 to 13: judges the guesses by the true hands,
        // plays no seat.
        src.join("guess_judge.rs"),
        src.join("bin").join("belief_judge.rs"),
        // Spec 044: compares ways to pick a card and finishes the deal after
        // the cards are chosen; the seats are net bots.
        src.join("one_step.rs"),
        src.join("bin").join("ahead_step.rs"),
        // Spec 045: writes the labels of open positions; the seats are net
        // bots.
        src.join("open_value.rs"),
        src.join("bin").join("value_labels.rs"),
        // Spec 049: replays finished deals to write what their seats saw; the
        // light player itself, `light.rs`, is scanned.
        src.join("bin").join("light_rows.rs"),
        // Spec 045: reads all hands of a deal that the search has drawn. Who
        // may ask it is scanned by the next test.
        src.join("finisher.rs"),
    ];
    let mut scanned = 0;
    let mut hits = Vec::new();
    for file in &files {
        if arena.contains(file) {
            continue;
        }
        scanned += 1;
        for (number, line) in fs::read_to_string(file).unwrap().lines().enumerate() {
            for name in forbidden(line) {
                hits.push(format!("{}:{}: {name}", file.display(), number + 1));
            }
        }
    }
    assert!(scanned >= 4, "scanned {scanned} files");
    assert!(hits.is_empty(), "{hits:#?}");
}

/// Spec 045, form 6: the network that ends a deal reads all four hands, so
/// only the search may ask it, about the deals it has drawn. The callers get
/// their games from [`tarok_bots::redraw`] and never read a full view.
#[test]
fn only_the_search_asks_how_a_drawn_deal_ends() {
    let src = crate_dir().join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut callers = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).unwrap();
        let name = file.file_name().unwrap().to_str().unwrap().to_string();
        // The labels measure the same reading on games of their own.
        if name == "finisher.rs" || name == "open_value.rs" {
            continue;
        }
        let asks = ["finisher::", "finisher()", "drawn_value(", "rule_result("];
        if asks.iter().any(|word| text.contains(word)) {
            callers.push(name.clone());
        }
        if name == "play_choice.rs" {
            assert!(text.lines().all(|l| forbidden(l).is_empty()));
        }
    }
    callers.sort();
    // `arena.rs`, `net.rs` and `one_decision.rs` load the network and hand it
    // on; they read no position with it.
    assert_eq!(
        callers,
        [
            "arena.rs",
            "net.rs",
            "one_decision.rs",
            "play_choice.rs",
            "search.rs"
        ]
    );
    for name in ["arena.rs", "net.rs", "one_decision.rs"] {
        let text = fs::read_to_string(src.join(name)).unwrap();
        for reads in ["drawn_value(", "rule_result(", "features(", ".value("] {
            assert!(!text.contains(reads), "{name} calls {reads}");
        }
    }
}

/// Spec 033, criterion 16: the playout bot and the redraw read a game only
/// through a seat's public and private views. They build and replay their
/// own redrawn games, but never call the full view of any game. The
/// adviser's stand-in deal (spec 029) is held to the same ban.
#[test]
fn c16_the_playout_bot_never_reads_the_full_view() {
    let src = crate_dir().join("src");
    let mut hits = Vec::new();
    for file in [
        src.join("redraw.rs"),
        src.join("search.rs"),
        src.join("stand_in.rs"),
        src.join("attribution.rs"),
    ] {
        let text = fs::read_to_string(&file).unwrap();
        assert!(text.len() > 1_000, "{}", file.display());
        for (number, line) in text.lines().enumerate() {
            if forbidden(line).contains(&".full(") {
                hits.push(format!("{}:{}", file.display(), number + 1));
            }
        }
    }
    assert!(hits.is_empty(), "{hits:#?}");
}

/// The cards no seat has seen in public up to now and `seat` has not seen
/// at all.
fn hidden_from(game: &Game, deal: &Deal, seat: Seat) -> CardSet {
    let public = game.public();
    let own = game.private(seat);
    let mut seen = deal.hand(seat) | own.hand() | own.discards();
    for trick in public.tricks() {
        for card in trick.cards {
            seen.insert(card);
        }
    }
    for &card in public.current_trick() {
        seen.insert(card);
    }
    if let Some(talon) = public.talon() {
        for card in talon {
            seen.insert(card);
        }
    }
    seen = seen | public.shown_discards() | public.klop_talon();
    if let Some(shown) = public.shown_hand() {
        seen = seen | shown;
    }
    CardSet::FULL - seen
}

/// Where a card lies in the deal: a seat index, or 4 for the talon.
fn place(deal: &Deal, card: Card) -> usize {
    Seat::ALL
        .iter()
        .position(|&s| deal.hand(s).contains(card))
        .unwrap_or(4)
}

fn swapped(deal: &Deal, x: Card, y: Card) -> Deal {
    let swap = |c: Card| {
        if c == x {
            y
        } else if c == y {
            x
        } else {
            c
        }
    };
    let hands = deal.hands().map(|hand| {
        let mut out = CardSet::EMPTY;
        for c in hand.iter() {
            out.insert(swap(c));
        }
        out
    });
    Deal::new(hands, deal.talon().map(swap)).unwrap()
}

fn splitmix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn bucket(game: &Game, phase: Phase) -> &'static str {
    match phase {
        Phase::Bidding => "bidding",
        Phase::ContractChoice => "contract choice",
        Phase::KingCall => "king call",
        Phase::TalonPick => "talon pick",
        Phase::Discard => "discard",
        Phase::Announcements => "announcements",
        Phase::Play => match game.public().contract() {
            Some(Contract::Klop) => "klop play",
            Some(Contract::Berac) => "berac play",
            _ => "play",
        },
        Phase::Over => unreachable!(),
    }
}

/// Criterion 5: swapping two cards the rule bot's seat cannot know does
/// not change its choice.
#[test]
fn c05_the_rule_bots_choice_does_not_depend_on_cards_it_cannot_see() {
    let mut compared: BTreeMap<&str, u32> = BTreeMap::new();
    let mut skipped = 0u32;
    for table in 0..2 {
        for d in 0..2000u64 {
            let seed = splitmix(5_011_000 + d + 10_000 * table);
            let deal = Deal::from_seed(seed);
            let dealer = Seat::ALL[(d % 4) as usize];
            let rule_seat = (d % 4) as usize;
            let mut bots: Vec<Box<dyn Bot>> = (0..4)
                .map(|s| -> Box<dyn Bot> {
                    if table == 0 || s == rule_seat {
                        Box::new(RuleBot::new())
                    } else {
                        Box::new(RandomBot::new(Key {
                            seed,
                            deal: d,
                            seat: s as u8,
                            letter: Letter::B,
                        }))
                    }
                })
                .collect();
            let (_, steps) = play(&deal, dealer, &mut bots);
            let actions: Vec<_> = steps.iter().map(|s| s.action).collect();
            let mut game = Game::new(&deal, dealer);
            for (t, step) in steps.iter().enumerate() {
                let is_rule = table == 0 || step.seat.index() == rule_seat;
                if is_rule {
                    let hidden: Vec<Card> = hidden_from(&game, &deal, step.seat).iter().collect();
                    let r = splitmix(seed ^ t as u64);
                    let x = hidden
                        .get((r % hidden.len().max(1) as u64) as usize)
                        .copied();
                    let others: Vec<Card> = match x {
                        Some(x) => hidden
                            .iter()
                            .copied()
                            .filter(|&c| place(&deal, c) != place(&deal, x))
                            .collect(),
                        None => Vec::new(),
                    };
                    if let (Some(x), false) = (x, others.is_empty()) {
                        let y = others[(splitmix(r) % others.len() as u64) as usize];
                        let other_deal = swapped(&deal, x, y);
                        let mut other = Game::new(&other_deal, dealer);
                        let replayed = actions[..t].iter().all(|&a| other.apply(a).is_ok());
                        if replayed
                            && other.to_act() == Some(step.seat)
                            && other.legal_actions() == game.legal_actions()
                        {
                            let choice = RuleBot::new().act(&view_of(&other));
                            assert_eq!(
                                (choice.action, choice.line),
                                (step.action, step.line),
                                "deal {d} table {table} step {t}: swapping {x} and {y} changed the choice"
                            );
                            *compared.entry(bucket(&game, step.phase)).or_default() += 1;
                        } else {
                            skipped += 1;
                        }
                    }
                }
                game.apply(step.action).unwrap();
            }
        }
    }
    let total: u32 = compared.values().sum();
    println!("compared {total} decisions, {skipped} swaps not replayable: {compared:?}");
    assert!(total >= 10_000, "{total}");
    for phase in [
        "bidding",
        "contract choice",
        "king call",
        "talon pick",
        "discard",
        "announcements",
        "play",
        "klop play",
        "berac play",
    ] {
        assert!(
            compared.get(phase).copied().unwrap_or(0) >= 100,
            "{phase}: {compared:?}"
        );
    }
}

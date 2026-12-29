//! Spec 052, criteria 2 to 5: the scoring calculator against the engine. A
//! finished deal is told as a player at the table would tell it, and the
//! calculator must write what the engine wrote.

use tarok_engine::{
    Action, Bonus, Card, CardSet, Contract, Deal, Game, Phase, Rank, Rules, Seat, Suit, Target,
    Trick, points,
};
use tarok_wasm::calculator::{Claim, Refused, Sheet, Side, calculate};
use tarok_wasm::parity::Picker;
use tarok_wasm::table::result_on;

const NOTHING: Claim = Claim {
    by: None,
    side: None,
};

fn no(seat: Seat) -> u8 {
    seat.index() as u8
}

/// The seat that played `card` in the trick, if it is in it.
fn player(trick: &Trick, card: Card) -> Option<Seat> {
    let position = trick.cards.iter().position(|&c| c == card)?;
    Some(trick.leader.plus(position))
}

/// What the players at the table know of a finished deal. Nothing here is
/// taken from the engine's score.
fn told(game: &Game) -> Sheet {
    let (public, full) = (game.public(), game.full());
    let contract = public.contract().unwrap();
    let normal = contract.is_normal();
    let brez = contract == Contract::SoloBrez;
    let tricks = public.tricks();
    let last = tricks.last().unwrap();
    let side = |seat: Seat| {
        if full.on_declarer_side(seat) {
            Side::Declarers
        } else {
            Side::Opponents
        }
    };
    // Solo brez counts the declarer's tricks: the talon is not in them.
    let pile = match public.declarer() {
        Some(declarer) if contract.is_high() => public.tricks_won(declarer),
        _ => full.declarer_pile(),
    };
    let together = |cards: CardSet| {
        if cards.is_subset(pile) {
            Some(Side::Declarers)
        } else if cards.is_subset(pile.complement()) {
            Some(Side::Opponents)
        } else {
            None
        }
    };
    let in_last = |card: Card| last.cards.contains(&card).then(|| side(last.winner));
    let all_twelve = [Side::Declarers, Side::Opponents]
        .into_iter()
        .find(|&s| tricks.iter().all(|t| side(t.winner) == s));
    let claim = |bonus: Bonus, made: Option<Side>| Claim {
        by: public.announced(bonus).map(no),
        side: made.filter(|_| normal),
    };

    // The mond: caught by the škis, or left in the talon.
    let no_trula_trick = public.rules().letter("S22") == Some('b');
    let mut mond = tricks
        .iter()
        .filter(|t| t.cards.contains(&Card::SKIS))
        .filter(|t| !(no_trula_trick && player(t, Card::PAGAT) == Some(t.winner)))
        .find_map(|t| player(t, Card::MOND));
    if normal && full.talon_rest().contains(Card::MOND) && !full.talon_rest_won() {
        mond = public.declarer();
    }

    let declarers_tricks = tricks
        .iter()
        .filter(|t| Some(t.winner) == public.declarer())
        .count();
    let kings: CardSet = Suit::ALL
        .into_iter()
        .map(|s| Card::court(s, Rank::Kralj))
        .collect();
    let trula: CardSet = [Card::PAGAT, Card::MOND, Card::SKIS].into_iter().collect();
    Sheet {
        rules: Some(public.rules().to_string()),
        radelci: public.radelci(),
        contract: contract.index() as u8,
        declarer: public.declarer().map(no),
        partner: full.partner().map(no),
        points: (normal || brez).then(|| points::count(pile)),
        on_a_card: points::thirds(pile) == 106,
        won: (contract.is_high() && !brez).then_some(match contract {
            Contract::Berac | Contract::OdprtiBerac => declarers_tricks == 0,
            _ => declarers_tricks == 12,
        }),
        klop: (contract == Contract::Klop)
            .then(|| Seat::ALL.map(|s| points::count(public.tricks_won(s)))),
        trula: claim(Bonus::Trula, together(trula)),
        kralji: claim(Bonus::Kralji, together(kings)),
        kralj_ultimo: claim(Bonus::KraljUltimo, public.called_king().and_then(in_last)),
        pagat_ultimo: claim(Bonus::PagatUltimo, in_last(Card::PAGAT)),
        pagat_player: player(last, Card::PAGAT).map(no),
        valat: claim(Bonus::Valat, all_twelve),
        kontra: Target::ALL.map(|t| public.kontra_level(t)),
        mond: mond.filter(|_| normal || brez).map(no),
    }
}

/// A deal of random legal actions, some seats with radelci.
fn random_deal(seed: u64, rules: Rules, pick: &mut Picker) -> (Game, Deal) {
    let deal = Deal::from_seed(seed);
    let radelci = std::array::from_fn(|_| pick.index(3) as u8);
    let mut game = Game::with_rules(&deal, Seat::ALL[pick.index(4)], radelci, rules);
    while game.phase() != Phase::Over {
        let legal: Vec<Action> = game.legal_actions().iter().collect();
        // The quiet choice most of the time: a pass, the lowest contract,
        // nothing announced. Else few deals have a normal contract or a
        // silent bonus.
        let quiet = match game.phase() {
            Phase::Bidding => Some(Action::Pass),
            Phase::ContractChoice => legal.first().copied(),
            Phase::Announcements => Some(Action::Done),
            _ => None,
        };
        let action = match quiet {
            Some(quiet) if legal.contains(&quiet) && pick.index(4) > 0 => quiet,
            _ => legal[pick.index(legal.len())],
        };
        game.apply(action).unwrap();
    }
    (game, deal)
}

/// How often the things happened that a random deal seldom has.
#[derive(Debug, Default)]
struct Seen {
    contracts: [u32; 12],
    announced: [u32; 5],
    silent: [u32; 5],
    kontra: [u32; 6],
    mond: u32,
    on_a_card: u32,
}

/// Compares `n` deals under the rules that `rules` gives.
fn compare(n: u64, salt: u64, mut rules: impl FnMut(&mut Picker) -> Rules) -> Seen {
    let mut pick = Picker::new(salt);
    let mut seen = Seen::default();
    for k in 0..n {
        let rules = rules(&mut pick);
        let (game, deal) = random_deal(salt * 1_000_000 + k, rules, &mut pick);
        let sheet = told(&game);
        let engine = result_on(&game, &deal, String::new()).unwrap();
        let mine = calculate(&sheet).unwrap_or_else(|e| panic!("{e:?}: {sheet:?}"));
        assert_eq!(mine.entries, engine.entries, "{sheet:?}");
        assert_eq!(mine.parts, engine.parts, "{sheet:?}");
        assert_eq!(mine.radelci_after, engine.radelci_after, "{sheet:?}");
        assert_eq!(mine.doubled, engine.doubled, "{sheet:?}");
        assert_eq!(mine.declarer_won, engine.declarer_won, "{sheet:?}");
        assert_eq!(mine.won_on_a_card, engine.won_on_a_card, "{sheet:?}");
        if sheet.points.is_some() {
            assert_eq!(mine.declarer_points, engine.declarer_points, "{sheet:?}");
            assert_eq!(mine.opponents_points, engine.opponents_points, "{sheet:?}");
        }
        assert_eq!(mine.announced, engine.announced);
        assert_eq!(mine.kontra, engine.kontra);
        seen.contracts[sheet.contract as usize] += 1;
        let claims = [
            sheet.trula,
            sheet.kralji,
            sheet.kralj_ultimo,
            sheet.pagat_ultimo,
            sheet.valat,
        ];
        for (b, claim) in claims.into_iter().enumerate() {
            seen.announced[b] += u32::from(claim.by.is_some());
            seen.silent[b] += u32::from(claim.by.is_none() && claim.side.is_some());
        }
        for (t, &level) in sheet.kontra.iter().enumerate() {
            seen.kontra[t] += u32::from(level > 0);
        }
        seen.mond += u32::from(sheet.mond.is_some());
        seen.on_a_card += u32::from(engine.won_on_a_card);
    }
    seen
}

#[test]
fn c2_ten_thousand_deals_of_each_preset() {
    for (k, name) in Rules::PRESETS.into_iter().enumerate() {
        let rules = Rules::preset(name).unwrap();
        let seen = compare(10_000, 100 + k as u64, |_| rules);
        println!("{name}: {seen:?}");
        for (contract, &count) in seen.contracts.iter().enumerate() {
            let played = rules.extra_contracts || !matches!(contract, 9 | 10);
            assert_eq!(count > 0, played, "{name}: contract {contract}: {seen:?}");
        }
        assert!(seen.announced.iter().all(|&n| n > 0), "{name}: {seen:?}");
        // A silent valat of random players is too rare to count on: case
        // `scoring.rs` below.
        assert!(seen.silent[..4].iter().all(|&n| n > 0), "{name}: {seen:?}");
        assert!(seen.kontra.iter().all(|&n| n > 0), "{name}: {seen:?}");
        assert!(seen.mond > 0 && seen.on_a_card > 0, "{name}: {seen:?}");
    }
}

#[test]
fn c2_ten_thousand_deals_under_random_rules() {
    let seen = compare(10_000, 200, |pick| {
        Rules::TOGGLES
            .into_iter()
            .fold(Rules::DEFAULT, |rules, id| {
                let letters = Rules::letters(id).unwrap();
                let letter = letters.chars().nth(pick.index(letters.len())).unwrap();
                rules.with(id, letter).unwrap()
            })
    });
    assert!(seen.contracts.iter().all(|&n| n > 0), "{seen:?}");
}

/// A contract with points, nothing said and no bonus.
fn plain(contract: u8, declarer: u8, partner: Option<u8>, points: u8) -> Sheet {
    Sheet {
        rules: None,
        radelci: [0; 4],
        contract,
        declarer: Some(declarer),
        partner,
        points: Some(points),
        on_a_card: false,
        won: None,
        klop: None,
        trula: NOTHING,
        kralji: NOTHING,
        kralj_ultimo: NOTHING,
        pagat_ultimo: NOTHING,
        pagat_player: None,
        valat: NOTHING,
        kontra: [0; 6],
        mond: None,
    }
}

fn high(contract: u8, declarer: u8, won: bool) -> Sheet {
    Sheet {
        points: None,
        won: Some(won),
        ..plain(contract, declarer, None, 0)
    }
}

fn klop(points: [u8; 4], radelci: [u8; 4]) -> Sheet {
    Sheet {
        declarer: None,
        points: None,
        klop: Some(points),
        radelci,
        ..plain(0, 0, None, 0)
    }
}

fn silent(side: Side) -> Claim {
    Claim {
        by: None,
        side: Some(side),
    }
}

fn said(by: u8, side: Option<Side>) -> Claim {
    Claim { by: Some(by), side }
}

/// The deals and their scores are worked out by hand in the engine's tests;
/// the name of each case says where.
#[test]
fn c3_hand_written_deals() {
    use Side::{Declarers, Opponents};
    let with_c = || plain(1, 0, Some(2), 52);
    let solo = || plain(4, 1, None, 31);
    let alone = || Sheet {
        mond: Some(1),
        ..plain(2, 3, None, 54)
    };
    let check = |name: &str, sheet: Sheet, entries: [i32; 4], radelci: [u8; 4]| {
        let r = calculate(&sheet).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(r.entries, entries, "{name}");
        assert_eq!(r.radelci_after, radelci, "{name}");
    };

    let sheet = Sheet {
        trula: silent(Declarers),
        ..with_c()
    };
    check("written.rs, deal 1", sheet, [35, 0, 35, 0], [0; 4]);
    let sheet = Sheet {
        trula: silent(Declarers),
        ..solo()
    };
    check("written.rs, deal 2", sheet, [0, -35, 0, 0], [0; 4]);
    let sheet = Sheet {
        kralji: silent(Declarers),
        ..alone()
    };
    check("written.rs, deal 3", sheet, [0, -20, 0, 50], [0; 4]);
    let sheet = Sheet {
        trula: said(0, Some(Declarers)),
        kontra: [0, 1, 0, 0, 0, 0],
        ..with_c()
    };
    check("written_deals.rs, deal 1", sheet, [65, 0, 65, 0], [0; 4]);
    let sheet = Sheet {
        trula: silent(Declarers),
        valat: said(1, None),
        ..solo()
    };
    check("written_deals.rs, deal 2", sheet, [0, -500, 0, 0], [1; 4]);
    let sheet = Sheet {
        kralji: said(0, Some(Declarers)),
        kontra: [1, 0, 0, 0, 0, 0],
        ..alone()
    };
    check("written_deals.rs, deal 3", sheet, [0, -20, 0, 100], [0; 4]);

    // The three examples of the source (scoring_b.rs, c31). There the side
    // writes pagat ultimo.
    let sheet = Sheet {
        rules: Some("S41=a".into()),
        pagat_ultimo: said(2, None),
        ..plain(2, 2, Some(0), 35)
    };
    check("scoring_b.rs, source 1", sheet, [-70, 0, -70, 0], [0; 4]);
    let sheet = Sheet {
        trula: said(2, Some(Declarers)),
        ..plain(4, 2, None, 51)
    };
    check("scoring_b.rs, source 2", sheet, [0, 0, 75, 0], [0; 4]);
    let sheet = Sheet {
        trula: silent(Declarers),
        kralj_ultimo: said(2, Some(Declarers)),
        mond: Some(1),
        ..plain(3, 0, Some(2), 43)
    };
    check("scoring_b.rs, source 3", sheet, [70, -20, 70, 0], [0; 4]);

    let sheet = Sheet {
        valat: said(0, Some(Declarers)),
        kontra: [0, 0, 0, 0, 0, 1],
        mond: Some(1),
        ..plain(4, 0, None, 70)
    };
    check("scoring_b.rs, valat", sheet, [1_000, -20, 0, 0], [1; 4]);
    let sheet = Sheet {
        valat: silent(Opponents),
        mond: Some(2),
        ..plain(1, 0, Some(2), 0)
    };
    check("scoring.rs, all twelve", sheet, [-250, 0, -270, 0], [1; 4]);

    // Silent, for the declarer's side: the radelc doubles, and under S26 b
    // the partner writes half.
    let sheet = Sheet {
        rules: Some("S26=b".into()),
        radelci: [1, 0, 0, 0],
        valat: silent(Declarers),
        ..plain(1, 0, Some(2), 70)
    };
    check(
        "the declarer's silent valat",
        sheet,
        [500, 0, 250, 0],
        [1; 4],
    );
    // What a valat takes the place of is not asked for.
    let sheet = Sheet {
        points: None,
        valat: silent(Declarers),
        pagat_ultimo: silent(Declarers),
        ..solo()
    };
    check("a pagat beside a valat", sheet, [0, 250, 0, 0], [1; 4]);

    let sheet = klop([0, 7, 19, 44], [0; 4]);
    check("flow_c.rs, seed 11", sheet, [70, 0, 0, -70], [1; 4]);
    let sheet = klop([27, 17, 17, 9], [2; 4]);
    check("flow_c.rs, seed 8", sheet, [-25, -15, -15, -10], [3; 4]);
    let sheet = klop([30, 15, 0, 25], [1; 4]);
    check("flow_c.rs, seed 9", sheet, [0, 0, 140, 0], [2, 2, 1, 2]);
    let sheet = Sheet {
        kontra: [4, 0, 0, 0, 0, 0],
        mond: Some(1),
        ..plain(8, 3, None, 30)
    };
    check("flow_c.rs, seed 368", sheet, [0, -20, 0, -1_280], [1; 4]);
    let sheet = Sheet {
        kontra: [2, 0, 0, 0, 0, 0],
        ..high(11, 0, true)
    };
    check("flow_c.rs, valat", sheet, [2_000, 0, 0, 0], [1; 4]);
    let sheet = Sheet {
        rules: Some("S6=a".into()),
        kontra: [1, 0, 0, 0, 0, 0],
        ..high(9, 1, false)
    };
    check("flow_c_extra.rs", sheet, [0, -180, 0, 0], [1; 4]);
}

#[test]
fn c5_thirty_five_points_win_only_with_a_card() {
    let with = |points, on_a_card| {
        calculate(&Sheet {
            on_a_card,
            ..plain(3, 0, Some(1), points)
        })
        .unwrap()
    };
    assert_eq!(with(35, false).entries, [-30, -30, 0, 0]);
    assert!(!with(35, false).declarer_won);
    assert_eq!(with(35, true).entries, [30, 30, 0, 0]);
    assert!(with(35, true).won_on_a_card);
    // The mark means nothing beside another count.
    assert_eq!(with(40, true), with(40, false));
    assert_eq!(with(34, true), with(34, false));
}

#[test]
fn c4_what_cannot_be_is_refused() {
    let deal = || plain(1, 0, Some(2), 40);
    let refused = |why: Refused, sheet: Sheet| assert_eq!(calculate(&sheet), Err(why));
    let rules = Some("S99=a".into());
    refused(Refused::Rules, Sheet { rules, ..deal() });
    let contract = 12;
    refused(Refused::Contract, Sheet { contract, ..deal() });
    // Odprti berač with the switch off.
    refused(Refused::Contract, high(9, 1, true));
    for declarer in [None, Some(4)] {
        refused(Refused::Declarer, Sheet { declarer, ..deal() });
    }
    let partner = Some(0);
    refused(Refused::Partner, Sheet { partner, ..deal() });
    refused(Refused::Partner, plain(4, 0, Some(2), 40));
    for points in [None, Some(71)] {
        refused(Refused::Points, Sheet { points, ..deal() });
    }
    // The trula alone is 13 points, the four kings are 17.
    let few = |points, trula, kralji| Sheet {
        trula,
        kralji,
        ..plain(1, 0, Some(2), points)
    };
    let (ours, theirs) = (silent(Side::Declarers), silent(Side::Opponents));
    refused(Refused::BonusPoints, few(12, ours, NOTHING));
    refused(Refused::BonusPoints, few(16, NOTHING, ours));
    refused(Refused::BonusPoints, few(29, ours, ours));
    refused(Refused::BonusPoints, few(58, theirs, NOTHING));
    for sheet in [
        few(13, ours, NOTHING),
        few(17, NOTHING, ours),
        few(57, theirs, NOTHING),
    ] {
        assert!(calculate(&sheet).is_ok(), "{sheet:?}");
    }
    // All the points are all the tricks, or none of them: a valat. In solo
    // brez the talon's six cards are the opponents'.
    refused(Refused::AllTricks, plain(1, 0, Some(2), 70));
    refused(Refused::AllTricks, plain(4, 0, None, 0));
    refused(Refused::Talon, plain(8, 0, None, 69));
    for sheet in [
        plain(1, 0, Some(2), 69),
        plain(1, 0, Some(2), 1),
        plain(8, 0, None, 68),
        plain(8, 0, None, 0),
    ] {
        assert!(calculate(&sheet).is_ok(), "{sheet:?}");
    }
    // The pagat and the called king of the last trick lie in the winner's pile.
    let mixed = Sheet {
        pagat_ultimo: silent(Side::Opponents),
        pagat_player: Some(1),
        ..few(40, ours, NOTHING)
    };
    refused(Refused::LastCard, mixed);
    let mixed = Sheet {
        kralj_ultimo: theirs,
        ..few(40, NOTHING, ours)
    };
    refused(Refused::LastCard, mixed);
    refused(Refused::KlopPoints, klop([10; 4], [0; 4]));
    // Three rounded piles may be one off, two may not.
    refused(Refused::KlopPoints, klop([36, 35, 0, 0], [0; 4]));
    assert!(calculate(&klop([24, 24, 23, 0], [0; 4])).is_ok());
    let won = None;
    refused(
        Refused::Won,
        Sheet {
            won,
            ..high(7, 0, true)
        },
    );
    // Kralj ultimo without a called king, or announced by an opponent.
    let kralj_ultimo = silent(Side::Declarers);
    let sheet = plain(4, 0, None, 40);
    refused(
        Refused::KraljUltimo,
        Sheet {
            kralj_ultimo,
            ..sheet
        },
    );
    let kralj_ultimo = said(1, None);
    refused(
        Refused::KraljUltimo,
        Sheet {
            kralj_ultimo,
            ..deal()
        },
    );
    // One side takes the last trick.
    let two_winners = Sheet {
        kralj_ultimo: silent(Side::Declarers),
        pagat_ultimo: silent(Side::Opponents),
        pagat_player: Some(1),
        ..deal()
    };
    refused(Refused::LastTrick, two_winners);
    // Who played the pagat decides who writes it (S41 b, the Default).
    let pagat_ultimo = silent(Side::Declarers);
    refused(
        Refused::PagatPlayer,
        Sheet {
            pagat_ultimo,
            ..deal()
        },
    );
    // Only the pagat's holder announces it.
    let pagat_ultimo = said(1, None);
    refused(
        Refused::PagatPlayer,
        Sheet {
            pagat_ultimo,
            pagat_player: Some(2),
            ..deal()
        },
    );
    // Too high, and a bonus nobody announced.
    for kontra in [[5, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0]] {
        refused(Refused::Kontra, Sheet { kontra, ..deal() });
    }
    let mond = Some(1);
    refused(
        Refused::Mond,
        Sheet {
            mond,
            ..high(7, 0, true)
        },
    );
    let trula = said(4, None);
    refused(Refused::Announced, Sheet { trula, ..deal() });
    let trula = silent(Side::Declarers);
    refused(
        Refused::Announced,
        Sheet {
            trula,
            ..high(7, 0, true)
        },
    );
}

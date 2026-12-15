//! Spec 036, criterion 5: 2,000 random deals per rule set, for the four
//! presets and 16 rule sets drawn from a fixed seed. Every deal ends.
//! Cards are conserved and the 70 points hold. The rewards sum to zero
//! within the bound of `docs/encoding.md` section 4. Every legal action
//! maps to a slot of the current phase.
//!
//! The switch of spec 010 stays off: spec 037 takes it through training
//! (spec 036, reading 16).

mod common;

use common::rule_sets;
use tarok_engine::encode::rewards;
use tarok_engine::{
    Action, Bonus, CardSet, Contract, Deal, Game, Phase, Rules, Seat, Target, points,
};

const DEALS: u64 = 2_000;

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// The slot ranges of `docs/encoding.md` section 5, written out.
fn range(phase: Phase) -> std::ops::Range<usize> {
    match phase {
        Phase::Bidding | Phase::ContractChoice => 0..13,
        Phase::KingCall => 13..17,
        Phase::TalonPick => 17..23,
        Phase::Discard => 23..77,
        // 89 is the raise to barvni valat, with the switch on.
        Phase::Announcements => 77..90,
        Phase::Play => 90..144,
        Phase::Over => unreachable!("no action after the end"),
    }
}

/// One random deal under `rules`. In the auction a pass one time in
/// two. In the round "done" two times in three
/// and a valat one time in eight, so the deals are not all valat.
fn play(seed: u64, rules: Rules) -> Game {
    let radelci = [(seed % 3) as u8, (seed / 3 % 2) as u8, 0, 1];
    let dealer = Seat::ALL[(seed % 4) as usize];
    let mut game = Game::with_rules(&Deal::from_seed(seed), dealer, radelci, rules);
    let mut rng = Rng::new(seed ^ 0x036);
    let mut steps = 0;
    while game.phase() != Phase::Over {
        steps += 1;
        assert!(steps < 400, "seed {seed}: the deal does not end");
        let legal = game.legal_actions();
        assert!(!legal.is_empty(), "seed {seed}: no legal action");
        let slots = range(game.phase());
        for action in legal.iter() {
            let slot = action.slot();
            assert!(
                slots.contains(&slot),
                "seed {seed}: {action:?} in {:?}",
                game.phase()
            );
            assert_eq!(Action::from_slot(slot), Some(action));
        }
        let mut action = legal.nth(rng.below(legal.len() as usize) as u32).unwrap();
        // In the auction a pass one time in two, so klop comes up.
        if game.phase() == Phase::Bidding && legal.contains(Action::Pass) && rng.below(2) == 0 {
            action = Action::Pass;
        }
        if game.phase() == Phase::Announcements {
            if rng.below(3) != 0 {
                action = Action::Done;
            }
            if action == Action::Announce(Bonus::Valat) && rng.below(8) != 0 {
                action = Action::Done;
            }
        }
        game.apply(action).expect("a legal action is accepted");
    }
    game
}

fn check(label: &str, seed: u64, game: &Game) {
    let public = game.public();
    // S18 (reading 4): no target goes past the rules' top level.
    let top = public.rules().kontra_levels.max_level();
    for target in Target::ALL {
        assert!(
            public.kontra_level(target) <= top,
            "{label}, seed {seed}: {target:?} past level {top}"
        );
    }
    let full = game.full();
    let contract = public.contract().expect("a contract");
    // Cards are conserved: the cards played, the hands left after an
    // early end (D163), the discards and the talon not taken hold every
    // card once.
    let mut played = CardSet::EMPTY;
    for trick in public.tricks() {
        for card in trick.cards {
            assert!(played.insert(card), "{label}, seed {seed}: {card} twice");
        }
    }
    if contract == Contract::Klop {
        assert_eq!(public.tricks().len(), 12, "{label}, seed {seed}");
        let piles = Seat::ALL
            .iter()
            .fold(CardSet::EMPTY, |all, &seat| all | public.tricks_won(seat));
        assert_eq!(piles, CardSet::FULL, "{label}, seed {seed}");
        let thirds: u16 = Seat::ALL
            .iter()
            .map(|&seat| points::thirds(public.tricks_won(seat)))
            .sum();
        assert_eq!(thirds, 210, "{label}, seed {seed}");
    } else {
        let parts = [
            played,
            full.hands()
                .iter()
                .fold(CardSet::EMPTY, |all, &hand| all | hand),
            full.discards(),
            full.talon_rest(),
        ];
        let count: u32 = parts.iter().map(|part| part.len()).sum();
        let union = parts.iter().fold(CardSet::EMPTY, |all, &part| all | part);
        assert_eq!((count, union), (54, CardSet::FULL), "{label}, seed {seed}");
        if public.tricks().len() < 12 {
            assert!(contract.is_high(), "{label}, seed {seed}: early end");
        }
        let pile = full.declarer_pile();
        assert_eq!(
            points::count(pile) + points::count(pile.complement()),
            70,
            "{label}, seed {seed}"
        );
    }
    // The rewards: zero-sum, and each seat's parts sum to its reward.
    let score = game.score().expect("the deal is over");
    let reward = rewards(&score);
    let largest = reward
        .reward
        .iter()
        .chain(reward.parts.iter().flatten())
        .fold(1f32, |m, r| m.max(r.abs()));
    let total: f32 = reward.reward.iter().sum();
    assert!(
        total.abs() < 1e-6 * largest,
        "{label}, seed {seed}: {total}"
    );
    for seat in 0..4 {
        let sum: f32 = reward.parts[seat].iter().sum();
        assert!(
            (sum - reward.reward[seat]).abs() < 1e-6 * largest,
            "{label}, seed {seed}: {sum} against {}",
            reward.reward[seat]
        );
    }
}

#[test]
fn every_rule_set_plays_whole_deals() {
    let sets = rule_sets();
    assert_eq!(sets.len(), 20);
    for (label, rules) in &sets {
        let mut contracts = [0u32; 12];
        for seed in 0..DEALS {
            let game = play(seed, *rules);
            contracts[game.public().contract().unwrap().index()] += 1;
            check(label, seed, &game);
        }
        // The random play reaches klop, the normal and the high contracts.
        assert!(contracts[Contract::Klop.index()] > 0, "{label}: no klop");
        // Tri alone is too rare here: it loses the auction to every other bid.
        let normal: u32 = (1..=6).map(|i| contracts[i]).sum();
        assert!(normal > 0, "{label}: no normal contract");
        for contract in [Contract::OdprtiBerac, Contract::BarvniValat] {
            assert_eq!(
                contracts[contract.index()] > 0,
                rules.extra_contracts,
                "{label}: {contract}"
            );
        }
        assert!(contracts[Contract::Berac.index()] > 0, "{label}: no berač");
    }
}

#[test]
fn the_drawn_rule_sets_cover_every_value() {
    let sets = rule_sets();
    for id in &Rules::TOGGLES[1..] {
        for letter in Rules::letters(id).unwrap().chars() {
            assert!(
                sets.iter()
                    .any(|(_, rules)| rules.letter(id) == Some(letter)),
                "{id}={letter} never drawn"
            );
        }
    }
}

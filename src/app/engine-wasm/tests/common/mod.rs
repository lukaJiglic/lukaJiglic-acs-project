//! Shared by the native tests of the binding.

use tarok_engine::{CardSet, Deal, Game, Seat};
use tarok_wasm::parity::Picker;

/// The user's hand and the public history are kept; the other three seats'
/// unplayed, unshown cards are dealt among them again, keeping each seat's
/// count. Returns a game in which the same actions are replayed, if they
/// are all legal there.
pub fn swapped(
    game: &Game,
    seed: u64,
    dealer: Seat,
    radelci: [u8; 4],
    pick: &mut Picker,
) -> Option<Game> {
    let deal = Deal::from_seed(seed);
    let full = game.full();
    let public = game.public();
    let declarer = public.declarer();
    // Cards each seat has played or shown so far stay with it.
    let mut fixed = [CardSet::EMPTY; 4];
    for trick in public.tricks() {
        for (k, card) in trick.cards.iter().enumerate() {
            fixed[trick.leader.plus(k).index()].insert(*card);
        }
    }
    if let Some(leader) = public.leader() {
        for (k, card) in public.current_trick().iter().enumerate() {
            fixed[leader.plus(k).index()].insert(*card);
        }
    }
    // The declarer's discards and the cards it took from the talon stay too.
    let taken = public.taken_cards();
    if let Some(d) = declarer {
        fixed[d.index()] = fixed[d.index()] | full.discards();
    }
    let mut pool: Vec<_> = Vec::new();
    let mut counts = [0usize; 4];
    for seat in [1usize, 2, 3] {
        let original = deal.hand(Seat::ALL[seat]);
        let free = original.difference(fixed[seat]);
        counts[seat] = free.len() as usize;
        pool.extend(free.iter());
    }
    // The talon joins the pool where the user has not seen it: all of it
    // before it is shown (and in berač, solo brez, valat), and in klop the
    // cards not yet given to a trick.
    let talon = deal.talon();
    let given = public.klop_talon();
    let talon_free: Vec<usize> = (0..6)
        .filter(|&k| public.talon().is_none() && !given.contains(talon[k]))
        .collect();
    pool.extend(talon_free.iter().map(|&k| talon[k]));
    // A fresh deal of the pool.
    for i in (1..pool.len()).rev() {
        let j = pick.index(i + 1);
        pool.swap(i, j);
    }
    let mut hands = deal.hands();
    let mut at = 0;
    for seat in [1usize, 2, 3] {
        let original = deal.hand(Seat::ALL[seat]);
        let kept = original.intersection(fixed[seat]).difference(taken);
        let mut hand = kept;
        for card in &pool[at..at + counts[seat]] {
            hand.insert(*card);
        }
        at += counts[seat];
        hands[seat] = hand;
    }
    let mut new_talon = talon;
    for &k in &talon_free {
        new_talon[k] = pool[at];
        at += 1;
    }
    let alt = Deal::new(hands, new_talon).ok()?;
    let mut g = Game::with_radelci(&alt, dealer, radelci);
    for action in full.actions() {
        g.apply(action).ok()?;
    }
    Some(g)
}

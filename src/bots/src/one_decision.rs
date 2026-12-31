//! The network's answer to one decision of one seat, in real slots and
//! cards (spec 025, criteria 1 and 2). The net bot chooses from it, and the
//! app's explanation panel shows it, so the two cannot drift apart.

use std::sync::Arc;

use tarok_engine::encode::suits::real_card_rows;
use tarok_engine::encode::{N_ACTIONS, SuitOrder};
use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::net::NetError;
use tarok_engine::{Action, ActionSet, CardSet, Phase, PublicPartner, Seat, Suit};

use crate::finisher::Finisher;
use crate::net::{
    Model, OUTPUT_LEN, Observation, SeatAgent, most_likely, observe_for, order_for, probabilities,
    real_outputs,
};
use crate::view::BotView;

/// The suit order that swaps `suit` with pik and leaves the other two.
pub fn home(suit: Suit) -> SuitOrder {
    let mut places = [0, 1, 2, 3];
    places.swap(usize::from(suit.index()), usize::from(Suit::Pik.index()));
    SuitOrder::from_places(places).expect("a permutation")
}

/// `suit` in the place of pik and the other three in the places left, in
/// the order of the seat's dealt hand ([`SuitOrder::from_hand`]: longest
/// first, then the higher cards). So the network's answer does not depend on
/// the names of the suits. Kings with exactly the same share go to the first
/// suit, as every tie does.
fn home_by_hand(suit: Suit, dealt: CardSet) -> SuitOrder {
    let by_hand = SuitOrder::from_hand(dealt);
    let mut rest: Vec<Suit> = Suit::ALL.into_iter().filter(|&s| s != suit).collect();
    rest.sort_by_key(|&s| by_hand.suit(s).index());
    let mut places = [Suit::Pik.index(); 4];
    let free = Suit::ALL.into_iter().filter(|&s| s != Suit::Pik);
    for (s, place) in rest.into_iter().zip(free) {
        places[usize::from(s.index())] = place.index();
    }
    SuitOrder::from_places(places).expect("a permutation")
}

/// The suit order in which `model` reads the decision of `view`: the
/// called suit as pik for a network with home suits (spec 040, part 2),
/// else [`order_for`]. `None` at the king call of a network with home
/// suits, which asks once per king ([`OneDecision::cached`]).
pub fn reading_order(model: &Model, view: &BotView<'_>) -> Option<SuitOrder> {
    if model.home_suits() {
        if view.public().phase() == Phase::KingCall {
            return None;
        }
        if let Some(called) = view.public().called_suit() {
            return Some(home(called));
        }
    }
    Some(order_for(
        model.encoding_version(),
        view.public(),
        view.own(),
    ))
}

/// Does the search ask for a guess about the hidden cards at the decision of
/// `view`: a choice of cards, outside klop and berač, where the guess was
/// not measured (spec 044).
pub fn guesses(view: &BotView<'_>) -> bool {
    let public = view.public();
    public.phase() == Phase::Play
        && view.legal().len() > 1
        && public.contract().is_some_and(|c| !c.is_negative())
}

/// The input `model` reads at the decision of `view` in the order `order`:
/// what the net bot gives the network, and what the trainer of spec 042
/// learns from.
pub fn observation(model: &Model, view: &BotView<'_>, order: SuitOrder) -> Observation {
    observe_for(
        model.rules(),
        view.public(),
        view.own(),
        view.legal(),
        order,
    )
}

/// What the network says at one decision. The seat is observed as the net
/// bot observes it: the encoder, the rule inputs the model may read (spec
/// 036), and for encoding version 2 the seat's canonical suit order (spec
/// 034). Everything read from here is in real slots and cards again.
#[derive(Clone, Debug)]
pub struct OneDecision {
    order: SuitOrder,
    /// The actions the network chooses from, in its own order
    /// ([`crate::ModelRules::choosable`]).
    legal: ActionSet,
    /// The packed outputs, in the network's own order.
    out: Vec<f32>,
    /// The raw card rows of the belief network, by real card, where the
    /// model has one and the search asks for a guess (spec 044, part 2).
    belief: Option<Vec<f32>>,
    /// The model has a belief network whose guess the search would ask for
    /// here, and it was not asked: [`OneDecision::card_rows`] refuses.
    guess_left_out: bool,
    /// The model has a belief network, whatever the phase.
    with_belief: bool,
    /// The network that ends the drawn deals, if the model has one.
    finisher: Option<Arc<Finisher>>,
}

impl OneDecision {
    /// The cached form: `seat` holds the tokens of this seat's earlier
    /// decisions of the deal, and only the new ones are computed.
    pub fn cached(
        model: &Model,
        seat: &mut SeatAgent,
        view: &BotView<'_>,
    ) -> Result<OneDecision, NetError> {
        match reading_order(model, view) {
            None => OneDecision::king_call(view, |order| {
                OneDecision::read(model, seat, view, order, true)
            }),
            Some(order) => OneDecision::read(model, seat, view, order, true),
        }
    }

    /// As [`OneDecision::cached`], with a seat for every suit order, for many
    /// views of one decision: a seat that changes the order reads the whole
    /// public play anew, and the king call changes it for every king. The
    /// belief network is asked only with `guess`; without it the decision
    /// has the policy but cannot feed the search.
    pub(crate) fn cached_by_order(
        model: &Model,
        seats: &mut Vec<(SuitOrder, SeatAgent)>,
        view: &BotView<'_>,
        guess: bool,
    ) -> Result<OneDecision, NetError> {
        let mut read = |order: SuitOrder| {
            let at = seats
                .iter()
                .position(|(o, _)| *o == order)
                .unwrap_or_else(|| {
                    seats.push((order, model.new_seat()));
                    seats.len() - 1
                });
            OneDecision::read(model, &mut seats[at].1, view, order, guess)
        };
        match reading_order(model, view) {
            None => OneDecision::king_call(view, read),
            Some(order) => read(order),
        }
    }

    /// The decision read in the suit order `order`; with `guess` the belief
    /// network answers too, where the search would ask it.
    fn read(
        model: &Model,
        seat: &mut SeatAgent,
        view: &BotView<'_>,
        order: SuitOrder,
        guess: bool,
    ) -> Result<OneDecision, NetError> {
        seat.read_in(order);
        let o = observation(model, view, order);
        let out = seat.step(model, &o.tokens, o.n_tokens, &o.state, &o.mask)?;
        let legal = model
            .rules()
            .choosable(view.legal())
            .iter()
            .map(|a| order.action(a))
            .collect();
        let asked = model.belief().filter(|_| guesses(view));
        let belief = asked
            .filter(|_| guess)
            .map(|net| net.answer(&o.tokens, o.n_tokens, &o.state))
            .transpose()?
            .map(|mut rows| {
                real_card_rows(order, &mut rows, 4);
                rows
            });
        Ok(OneDecision {
            order,
            legal,
            out,
            guess_left_out: asked.is_some() && !guess,
            belief,
            with_belief: model.belief().is_some(),
            finisher: model.finisher().cloned(),
        })
    }

    /// The king call of a network with home suits (spec 040, part 2). The
    /// network is asked once per legal king, each time with that king's
    /// suit in the place of pik and the others by the hand, how likely it
    /// calls it there. These numbers, scaled to a sum of 1, are the policy;
    /// so no suit is preferred for its name. The estimate of each king is the one of its
    /// own question. The other outputs are those of the chosen king. `read`
    /// is the network's answer to `view` in a suit order.
    fn king_call(
        view: &BotView<'_>,
        mut read: impl FnMut(SuitOrder) -> Result<OneDecision, NetError>,
    ) -> Result<OneDecision, NetError> {
        // The talon is taken after the call: the hand is the dealt one.
        let dealt = view.own().hand();
        let mut best: Option<(f32, Vec<f32>)> = None;
        let mut logits = vec![f32::NEG_INFINITY; N_ACTIONS];
        let mut q = vec![0.0; N_ACTIONS];
        for action in view.legal().iter() {
            let Action::CallKing(suit) = action else {
                unreachable!("only kings are called in the king call");
            };
            let asked = read(home_by_hand(suit, dealt))?;
            let p = asked
                .probabilities()
                .into_iter()
                .find(|(a, _)| *a == action)
                .expect("a legal king")
                .1;
            let slot = action.slot();
            let out = asked.outputs();
            logits[slot] = p.max(f64::from(f32::MIN_POSITIVE)).ln() as f32;
            q[slot] = out[N_ACTIONS + slot];
            if best.as_ref().is_none_or(|(l, _)| logits[slot] > *l) {
                best = Some((logits[slot], out));
            }
        }
        let mut out = best.expect("a legal king").1;
        out[..N_ACTIONS].copy_from_slice(&logits);
        out[N_ACTIONS..2 * N_ACTIONS].copy_from_slice(&q);
        Ok(OneDecision {
            order: SuitOrder::IDENTITY,
            legal: view.legal(),
            out,
            belief: None,
            guess_left_out: false,
            with_belief: false,
            finisher: None,
        })
    }

    /// The whole-prefix form: the same bits, with no cache.
    pub fn whole(model: &Model, view: &BotView<'_>) -> Result<OneDecision, NetError> {
        OneDecision::cached(model, &mut model.new_seat(), view)
    }

    /// The 550 outputs ([`crate::net::pack`]): logits and q by real slot,
    /// the card locations by real card.
    pub fn outputs(&self) -> Vec<f32> {
        let mut out = self.out.clone();
        real_outputs(self.order, &mut out);
        out
    }

    /// The network that ends the drawn deals of the search, if the model has
    /// one ([`crate::finisher::drawn_value`]).
    pub fn finisher(&self) -> Option<&Finisher> {
        self.finisher.as_deref()
    }

    /// Does a belief network's guess come with this decision? Never outside
    /// the choices of [`guesses`].
    pub fn has_belief(&self) -> bool {
        self.belief.is_some()
    }

    /// Does the model have a belief network? True before the first card too,
    /// where no guess is asked for (spec 047).
    pub fn model_has_belief(&self) -> bool {
        self.with_belief
    }

    /// The raw card rows the draws of the search go by, four per real card:
    /// the belief network's, else the network's own.
    pub fn card_rows(&self) -> Vec<f32> {
        assert!(
            !self.guess_left_out,
            "this decision was read without the guess of the belief network"
        );
        match &self.belief {
            Some(rows) => rows.clone(),
            None => self.outputs().split_off(OUTPUT_LEN - 216),
        }
    }

    /// The action that `choose` picks from the logits and the legal set,
    /// both in the network's own order. So a version 2 network chooses the
    /// same in a suit-permuted deal, draws and ties included (spec 034).
    pub fn pick(&self, choose: impl FnOnce(&[f32], ActionSet) -> usize) -> Action {
        let slot = choose(&self.out[..N_ACTIONS], self.legal);
        self.order
            .real_action(Action::from_slot(slot).expect("a legal slot is an action"))
    }

    /// The most likely action, as the net bot takes it at T = 0.
    pub fn most_likely(&self) -> Action {
        self.pick(most_likely)
    }

    /// The policy at T = 1 over the actions the network chooses from. The
    /// sum runs in the network's order, so it has the same bits in a
    /// suit-permuted deal.
    pub fn probabilities(&self) -> Vec<(Action, f64)> {
        probabilities(&self.out[..N_ACTIONS], self.legal)
            .into_iter()
            .map(|(slot, p)| {
                let action = Action::from_slot(slot).expect("a legal slot is an action");
                (self.order.real_action(action), p)
            })
            .collect()
    }
}

/// Which seats can still be the one teammate of the seat of `own`, as the
/// partner head is measured: entry r is the seat r places after it, entry 0
/// is never true. The port of `ppo.possible_partners`, which reads it from
/// the state (`src/train/tarok_train/ppo.py`).
///
/// The called partner knows the declarer. An opponent knows it is not the
/// declarer. Once the declarer's partner is public, the declarer has that
/// seat and an opponent the one seat left. Before the teams are fixed, in
/// klop, and for a declarer alone, all three stay: there is no one teammate.
pub fn possible_partners(public: PublicView<'_>, own: PrivateView<'_>) -> [bool; 4] {
    let seat = own.seat();
    let relative = |other: Seat| (other.index() + 4 - seat.index()) % 4;
    let mut possible = [false, true, true, true];
    let Some(declarer) = public.declarer() else {
        return possible;
    };
    let partner = match public.partner() {
        PublicPartner::With(partner) => Some(partner),
        PublicPartner::NotKnown | PublicPartner::Alone => None,
    };
    let only = |other: Seat| {
        let mut one = [false; 4];
        one[relative(other)] = true;
        one
    };
    // A seat that is not the declarer has its role once the contract is
    // named, and where a king is called, once it is called.
    let has_role = public
        .contract()
        .is_some_and(|c| !c.calls_king() || public.called_suit().is_some());
    if declarer == seat {
        partner.map_or(possible, only)
    } else if !has_role {
        possible
    } else if own.is_called_partner() {
        only(declarer)
    } else {
        for other in [Some(declarer), partner].into_iter().flatten() {
            possible[relative(other)] = false;
        }
        possible
    }
}

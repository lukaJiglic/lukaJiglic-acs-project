//! The network's answer to one decision of one seat, in real slots and
//! cards (spec 025, criteria 1 and 2). The net bot chooses from it, and the
//! app's explanation panel shows it, so the two cannot drift apart.

use tarok_engine::encode::{N_ACTIONS, SuitOrder};
use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::net::NetError;
use tarok_engine::{Action, ActionSet, PublicPartner, Seat};

use crate::net::{
    Model, SeatAgent, most_likely, observe_for, order_for, probabilities, real_outputs,
};
use crate::view::BotView;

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
}

impl OneDecision {
    /// The cached form: `seat` holds the tokens of this seat's earlier
    /// decisions of the deal, and only the new ones are computed.
    pub fn cached(
        model: &Model,
        seat: &mut SeatAgent,
        view: &BotView<'_>,
    ) -> Result<OneDecision, NetError> {
        let order = order_for(model.encoding_version(), view.public(), view.own());
        let o = observe_for(
            model.rules(),
            view.public(),
            view.own(),
            view.legal(),
            order,
        );
        let out = seat.step(model, &o.tokens, o.n_tokens, &o.state, &o.mask)?;
        let legal = model
            .rules()
            .choosable(view.legal())
            .iter()
            .map(|a| order.action(a))
            .collect();
        Ok(OneDecision { order, legal, out })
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

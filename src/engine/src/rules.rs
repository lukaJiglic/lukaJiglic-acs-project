//! The rule switches a game is played with.
//!
//! One switch so far (spec 010, criteria 46 to 60, D165, D168): odprti
//! berač and barvni valat. Both are pinned off in the Default preset
//! (D44), in the environment and in every test that does not name the
//! switch. They are switched on together (reading 6 of spec 010). The G2
//! rule slots of the state stay zero either way.

/// The rules of one game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rules {
    /// Odprti berač may be bid and chosen (slot 10), and the declarer of
    /// solo tri, solo dve or solo ena may raise to barvni valat (slot 89).
    /// Slot 11, a bid of barvni valat, stays never legal (S7 b is out of
    /// scope).
    pub extra_contracts: bool,
}

impl Rules {
    /// The Default preset: the switch off.
    pub const DEFAULT: Rules = Rules {
        extra_contracts: false,
    };

    /// May this contract be bid, or named in the contract choice? The ten
    /// of [`Contract::PLAYED`], and odprti berač with the switch on.
    /// Barvni valat never: it is reached by the raise only.
    pub const fn may_bid(self, contract: crate::Contract) -> bool {
        contract.is_played()
            || (self.extra_contracts && matches!(contract, crate::Contract::OdprtiBerac))
    }
}

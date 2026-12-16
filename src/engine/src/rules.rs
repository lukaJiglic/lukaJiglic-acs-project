//! The rules a game is played with: the T0 toggles of spec 036 and the
//! switch of spec 010.
//!
//! Every toggle is its own typed field. [`Rules::DEFAULT`] is the user's
//! table (D44, D131, D197). [`Rules::preset`] gives the presets of spec 036
//! reading 19. The text form `S14=b,S25=b,...` names a toggle by its id in
//! `docs/planning/rule-switches.md` and a value by its letter; it starts
//! from the Default, and printing gives every toggle in [`Rules::TOGGLES`]
//! order.
//!
//! The switch (S6 and S7 together, D247; spec 010, criteria 46 to 60):
//! odprti berač and barvni valat, letter a on, b off. It is off in the
//! Default and in Tarok.net, on in pagat.com and Majority (spec 037).

use std::fmt;

macro_rules! toggle {
    (
        $(#[$doc:meta])*
        $name:ident, $id:literal { $( $(#[$vdoc:meta])* $variant:ident = $letter:literal ),+ $(,)? }
    ) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $( $(#[$vdoc])* $variant ),+
        }

        impl $name {
            /// The toggle's id in `rule-switches.md`.
            pub const ID: &'static str = $id;
            /// Its letters in order.
            pub const LETTERS: &'static str = concat!($($letter),+);

            /// The letter of this value.
            pub const fn letter(self) -> char {
                match self {
                    $( $name::$variant => $letter.as_bytes()[0] as char ),+
                }
            }

            /// The value of a letter, if it is one.
            pub fn from_letter(letter: char) -> Option<$name> {
                $( if letter == $letter.as_bytes()[0] as char { return Some($name::$variant); } )+
                None
            }
        }
    };
}

toggle! {
    /// S14: discarding taroks at the talon exchange.
    TarokDiscard, "S14" {
        /// a: any tarok but the trula may be discarded, shown.
        Allowed = "a",
        /// b: a tarok only when the hand forces it (reading 2).
        OnlyForced = "b",
    }
}

toggle! {
    /// S15: kralj ultimo.
    KraljUltimo, "S15" {
        /// a: 10 silent, 20 announced.
        Flat = "a",
        /// b: 10 / 20 when the partner wins the last trick with the king,
        /// 25 / 50 when the declarer does (reading 3).
        DeclarerHigher = "b",
    }
}

toggle! {
    /// S18: how many kontra levels.
    KontraLevels, "S18" {
        /// a: four (kontra, re, sub, mort), up to ×16.
        Four = "a",
        /// b: two (kontra, re), up to ×4 (reading 4).
        Two = "b",
    }
}

toggle! {
    /// S22: the mond in a trick the pagat wins as a trula trick.
    MondInTrula, "S22" {
        /// a: the mondfang applies.
        Mondfang = "a",
        /// b: no mondfang in that trick (reading 5).
        NoMondfang = "b",
    }
}

toggle! {
    /// S25: rounding of the difference and of klop entries.
    Rounding, "S25" {
        /// a: to the nearest 5, klop too.
        Nearest5 = "a",
        /// b: exact (reading 6).
        Exact = "b",
    }
}

toggle! {
    /// S26: what the partner writes.
    PartnerShare, "S26" {
        /// a: the same as the declarer.
        Same = "a",
        /// b: half (reading 7, open point E).
        Half = "b",
    }
}

toggle! {
    /// S28: when a seat is "full" in klop.
    KlopFull, "S28" {
        /// a: more than 35 (reading 8).
        MoreThan35 = "a",
        /// b: 35 or more.
        AtLeast35 = "b",
    }
}

toggle! {
    /// S29: the mondfang.
    MondfangValue, "S29" {
        /// a: −20.
        Twenty = "a",
        /// b: −21.
        TwentyOne = "b",
    }
}

toggle! {
    /// S31: solo brez.
    SoloBrez, "S31" {
        /// a: 80 flat.
        Flat = "a",
        /// b: 80 plus the difference (reading 9).
        PlusDifference = "b",
    }
}

toggle! {
    /// S32: what gives radelci.
    RadelcTriggers, "S32" {
        /// a: klop, berač and up, any valat (D164).
        KlopHighValat = "a",
        /// b: klop only.
        KlopOnly = "b",
        /// c: off (reading 10).
        Off = "c",
    }
}

toggle! {
    /// S33: when a radelc is cancelled.
    RadelcCancel, "S33" {
        /// a: only on a win.
        OnWin = "a",
        /// b: by the seat's next game as declarer, won or lost (reading 11).
        NextGame = "b",
    }
}

toggle! {
    /// S40: the trula in one trick.
    TrulaTrick, "S40" {
        /// a: the pagat wins only if it falls last (D131, D132).
        PagatLast = "a",
        /// b: the pagat wins in any order (reading 12).
        AnyOrder = "b",
    }
}

toggle! {
    /// S41: who writes pagat ultimo.
    PagatUltimoWriter, "S41" {
        /// a: the declarer's side, also against an opponent's pagat.
        Side = "a",
        /// b: only the seat that announced it or, unannounced, played the
        /// pagat to the last trick (spec 041, D323, D330).
        Player = "b",
    }
}

impl KontraLevels {
    /// The highest level a target may reach: 4 (mort) or 2 (re).
    pub const fn max_level(self) -> u8 {
        match self {
            KontraLevels::Four => crate::announce::MORT,
            KontraLevels::Two => 2,
        }
    }
}

impl MondfangValue {
    /// What the seat that lost the mond writes: −20 or −21.
    pub const fn entry(self) -> i32 {
        match self {
            MondfangValue::Twenty => -20,
            MondfangValue::TwentyOne => -21,
        }
    }
}

impl KlopFull {
    /// The fewest points with which a seat is full in klop.
    pub const fn from_points(self) -> u8 {
        match self {
            KlopFull::MoreThan35 => 36,
            KlopFull::AtLeast35 => 35,
        }
    }
}

impl Rounding {
    /// A whole number of points as written: to the nearest 5 under a (no
    /// count lies half way, so there are no ties), as it is under b.
    pub const fn apply(self, points: i32) -> i32 {
        match self {
            Rounding::Nearest5 => (points + 2).div_euclid(5) * 5,
            Rounding::Exact => points,
        }
    }
}

/// The rules of one game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rules {
    /// Odprti berač may be bid and chosen (slot 10), and the declarer of
    /// solo tri, solo dve or solo ena may raise to barvni valat (slot 89).
    /// Slot 11, a bid of barvni valat, stays never legal (S7 b is out of
    /// scope). Text id S6: a on, b off.
    pub extra_contracts: bool,
    pub discard_taroks: TarokDiscard,
    pub kralj_ultimo: KraljUltimo,
    pub kontra_levels: KontraLevels,
    pub mond_in_trula: MondInTrula,
    pub rounding: Rounding,
    pub partner_share: PartnerShare,
    pub klop_full: KlopFull,
    pub mondfang: MondfangValue,
    pub solo_brez: SoloBrez,
    pub radelc_triggers: RadelcTriggers,
    pub radelc_cancel: RadelcCancel,
    pub trula_trick: TrulaTrick,
    pub pagat_writer: PagatUltimoWriter,
}

impl Default for Rules {
    fn default() -> Rules {
        Rules::DEFAULT
    }
}

/// A rule text that cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RulesError {
    /// No T0 toggle has this id.
    UnknownToggle(String),
    /// The toggle has no value of this letter.
    UnknownLetter { toggle: String, letter: String },
    /// An item is not of the form `ID=letter`, or a toggle is given twice.
    Malformed(String),
}

impl fmt::Display for RulesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RulesError::UnknownToggle(id) => write!(f, "unknown rule toggle \"{id}\""),
            RulesError::UnknownLetter { toggle, letter } => {
                write!(f, "rule toggle {toggle} has no value \"{letter}\"")
            }
            RulesError::Malformed(item) => write!(f, "cannot read the rule item \"{item}\""),
        }
    }
}

impl std::error::Error for RulesError {}

impl Rules {
    /// The Default preset: the user's table (D44, D131, D197), the switch
    /// off.
    pub const DEFAULT: Rules = Rules {
        extra_contracts: false,
        discard_taroks: TarokDiscard::Allowed,
        kralj_ultimo: KraljUltimo::Flat,
        kontra_levels: KontraLevels::Four,
        mond_in_trula: MondInTrula::Mondfang,
        rounding: Rounding::Nearest5,
        partner_share: PartnerShare::Same,
        klop_full: KlopFull::AtLeast35,
        mondfang: MondfangValue::Twenty,
        solo_brez: SoloBrez::Flat,
        radelc_triggers: RadelcTriggers::KlopHighValat,
        radelc_cancel: RadelcCancel::OnWin,
        trula_trick: TrulaTrick::PagatLast,
        pagat_writer: PagatUltimoWriter::Player,
    };

    /// The toggle ids, in the order the text form prints them.
    pub const TOGGLES: [&'static str; 14] = [
        "S6",
        TarokDiscard::ID,
        KraljUltimo::ID,
        KontraLevels::ID,
        MondInTrula::ID,
        Rounding::ID,
        PartnerShare::ID,
        KlopFull::ID,
        MondfangValue::ID,
        SoloBrez::ID,
        RadelcTriggers::ID,
        RadelcCancel::ID,
        TrulaTrick::ID,
        PagatUltimoWriter::ID,
    ];

    /// The preset names, as records and the `--rules` flag spell them.
    pub const PRESETS: [&'static str; 4] = ["default", "pagat", "majority", "taroknet"];

    /// A preset by name (spec 036, reading 19). The switch is on in
    /// pagat.com and Majority since spec 037 (criterion 18).
    pub fn preset(name: &str) -> Option<Rules> {
        let d = Rules::DEFAULT;
        Some(match name {
            "default" => d,
            "pagat" => Rules {
                extra_contracts: true,
                klop_full: KlopFull::MoreThan35,
                trula_trick: TrulaTrick::AnyOrder,
                pagat_writer: PagatUltimoWriter::Side,
                ..d
            },
            "majority" => Rules {
                extra_contracts: true,
                discard_taroks: TarokDiscard::OnlyForced,
                rounding: Rounding::Exact,
                mondfang: MondfangValue::TwentyOne,
                trula_trick: TrulaTrick::AnyOrder,
                pagat_writer: PagatUltimoWriter::Side,
                ..d
            },
            "taroknet" => Rules {
                discard_taroks: TarokDiscard::OnlyForced,
                kralj_ultimo: KraljUltimo::DeclarerHigher,
                kontra_levels: KontraLevels::Two,
                rounding: Rounding::Exact,
                partner_share: PartnerShare::Half,
                mondfang: MondfangValue::TwentyOne,
                solo_brez: SoloBrez::PlusDifference,
                trula_trick: TrulaTrick::AnyOrder,
                pagat_writer: PagatUltimoWriter::Side,
                ..d
            },
            _ => return None,
        })
    }

    /// The name of the preset these rules equal, or "custom".
    pub fn preset_name(&self) -> &'static str {
        Rules::PRESETS
            .into_iter()
            .find(|name| Rules::preset(name) == Some(*self))
            .unwrap_or("custom")
    }

    /// The letters of a toggle, in order; `None` for an unknown id.
    pub fn letters(id: &str) -> Option<&'static str> {
        Some(match id {
            "S6" => "ab",
            TarokDiscard::ID => TarokDiscard::LETTERS,
            KraljUltimo::ID => KraljUltimo::LETTERS,
            KontraLevels::ID => KontraLevels::LETTERS,
            MondInTrula::ID => MondInTrula::LETTERS,
            Rounding::ID => Rounding::LETTERS,
            PartnerShare::ID => PartnerShare::LETTERS,
            KlopFull::ID => KlopFull::LETTERS,
            MondfangValue::ID => MondfangValue::LETTERS,
            SoloBrez::ID => SoloBrez::LETTERS,
            RadelcTriggers::ID => RadelcTriggers::LETTERS,
            RadelcCancel::ID => RadelcCancel::LETTERS,
            TrulaTrick::ID => TrulaTrick::LETTERS,
            PagatUltimoWriter::ID => PagatUltimoWriter::LETTERS,
            _ => return None,
        })
    }

    /// The letter of a toggle in these rules; `None` for an unknown id.
    pub fn letter(&self, id: &str) -> Option<char> {
        Some(match id {
            "S6" => {
                if self.extra_contracts {
                    'a'
                } else {
                    'b'
                }
            }
            TarokDiscard::ID => self.discard_taroks.letter(),
            KraljUltimo::ID => self.kralj_ultimo.letter(),
            KontraLevels::ID => self.kontra_levels.letter(),
            MondInTrula::ID => self.mond_in_trula.letter(),
            Rounding::ID => self.rounding.letter(),
            PartnerShare::ID => self.partner_share.letter(),
            KlopFull::ID => self.klop_full.letter(),
            MondfangValue::ID => self.mondfang.letter(),
            SoloBrez::ID => self.solo_brez.letter(),
            RadelcTriggers::ID => self.radelc_triggers.letter(),
            RadelcCancel::ID => self.radelc_cancel.letter(),
            TrulaTrick::ID => self.trula_trick.letter(),
            PagatUltimoWriter::ID => self.pagat_writer.letter(),
            _ => return None,
        })
    }

    /// These rules with one toggle set to a letter.
    pub fn with(mut self, id: &str, letter: char) -> Result<Rules, RulesError> {
        fn set<T>(
            slot: &mut T,
            value: Option<T>,
            id: &str,
            letter: char,
        ) -> Result<(), RulesError> {
            *slot = value.ok_or_else(|| RulesError::UnknownLetter {
                toggle: id.to_string(),
                letter: letter.to_string(),
            })?;
            Ok(())
        }
        match id {
            "S6" => {
                let on = match letter {
                    'a' => Some(true),
                    'b' => Some(false),
                    _ => None,
                };
                set(&mut self.extra_contracts, on, id, letter)?
            }
            TarokDiscard::ID => set(
                &mut self.discard_taroks,
                TarokDiscard::from_letter(letter),
                id,
                letter,
            )?,
            KraljUltimo::ID => set(
                &mut self.kralj_ultimo,
                KraljUltimo::from_letter(letter),
                id,
                letter,
            )?,
            KontraLevels::ID => set(
                &mut self.kontra_levels,
                KontraLevels::from_letter(letter),
                id,
                letter,
            )?,
            MondInTrula::ID => set(
                &mut self.mond_in_trula,
                MondInTrula::from_letter(letter),
                id,
                letter,
            )?,
            Rounding::ID => set(
                &mut self.rounding,
                Rounding::from_letter(letter),
                id,
                letter,
            )?,
            PartnerShare::ID => set(
                &mut self.partner_share,
                PartnerShare::from_letter(letter),
                id,
                letter,
            )?,
            KlopFull::ID => set(
                &mut self.klop_full,
                KlopFull::from_letter(letter),
                id,
                letter,
            )?,
            MondfangValue::ID => set(
                &mut self.mondfang,
                MondfangValue::from_letter(letter),
                id,
                letter,
            )?,
            SoloBrez::ID => set(
                &mut self.solo_brez,
                SoloBrez::from_letter(letter),
                id,
                letter,
            )?,
            RadelcTriggers::ID => set(
                &mut self.radelc_triggers,
                RadelcTriggers::from_letter(letter),
                id,
                letter,
            )?,
            RadelcCancel::ID => set(
                &mut self.radelc_cancel,
                RadelcCancel::from_letter(letter),
                id,
                letter,
            )?,
            TrulaTrick::ID => set(
                &mut self.trula_trick,
                TrulaTrick::from_letter(letter),
                id,
                letter,
            )?,
            PagatUltimoWriter::ID => set(
                &mut self.pagat_writer,
                PagatUltimoWriter::from_letter(letter),
                id,
                letter,
            )?,
            _ => return Err(RulesError::UnknownToggle(id.to_string())),
        }
        Ok(self)
    }

    /// Reads the text form: comma-separated `ID=letter` items, each
    /// changing the Default. An empty text is the Default. Spaces around an
    /// item are allowed; a toggle given twice is refused.
    pub fn parse(text: &str) -> Result<Rules, RulesError> {
        let mut rules = Rules::DEFAULT;
        if text.trim().is_empty() {
            return Ok(rules);
        }
        let mut seen: Vec<&str> = Vec::new();
        for item in text.split(',') {
            let item = item.trim();
            let Some((id, letter)) = item.split_once('=') else {
                return Err(RulesError::Malformed(item.to_string()));
            };
            let (id, letter) = (id.trim(), letter.trim());
            if id.is_empty() || letter.is_empty() || seen.contains(&id) {
                return Err(RulesError::Malformed(item.to_string()));
            }
            if Rules::letters(id).is_none() {
                return Err(RulesError::UnknownToggle(id.to_string()));
            }
            let mut chars = letter.chars();
            let (Some(one), None) = (chars.next(), chars.next()) else {
                return Err(RulesError::UnknownLetter {
                    toggle: id.to_string(),
                    letter: letter.to_string(),
                });
            };
            rules = rules.with(id, one)?;
            seen.push(id);
        }
        Ok(rules)
    }

    /// Reads a stored text form: the rules a game was played with. As
    /// [`Rules::parse`], but a text without S41 is from before engine
    /// 0.7.0, when the side wrote pagat ultimo, and keeps that rule (spec
    /// 041, criterion 5).
    pub fn parse_stored(text: &str) -> Result<Rules, RulesError> {
        let rules = Rules::parse(text)?;
        if text
            .split(',')
            .any(|item| item.trim().starts_with(PagatUltimoWriter::ID))
        {
            return Ok(rules);
        }
        Ok(rules.before_s41())
    }

    /// These rules as they were before S41 existed: the side writes pagat
    /// ultimo.
    pub const fn before_s41(mut self) -> Rules {
        self.pagat_writer = PagatUltimoWriter::Side;
        self
    }

    /// May this contract be bid, or named in the contract choice? The ten
    /// of [`Contract::PLAYED`], and odprti berač with the switch on.
    /// Barvni valat never: it is reached by the raise only.
    ///
    /// [`Contract::PLAYED`]: crate::Contract::PLAYED
    pub const fn may_bid(self, contract: crate::Contract) -> bool {
        contract.is_played()
            || (self.extra_contracts && matches!(contract, crate::Contract::OdprtiBerac))
    }
}

impl fmt::Display for Rules {
    /// Every toggle, `ID=letter`, in [`Rules::TOGGLES`] order.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, id) in Rules::TOGGLES.iter().enumerate() {
            if i > 0 {
                f.write_str(",")?;
            }
            let letter = self.letter(id).expect("a listed toggle");
            write!(f, "{id}={letter}")?;
        }
        Ok(())
    }
}

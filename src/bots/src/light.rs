//! The light player (spec 049): it plays the drawn deals of the search to
//! their end in place of `rule-v0`.
//!
//! A small network that has learned from the cards of the agent itself. Each
//! legal card is a set of numbers ([`question`]): what the seat sees of the
//! trick, the cards and the sides, what the card is, and what `rule-v0` would
//! play. The rows of these numbers are added, one layer follows, and the card
//! with the highest answer is played. So a card costs about as much as a card
//! of `rule-v0`, and a search can play out hundreds of deals with it.
//!
//! It reads the view of the seat that plays, as every bot. It plays the
//! normal contracts, solo brez and valat; in the others `rule-v0` stays.

use tarok_engine::net::{NetError, weights};
use tarok_engine::{Action, Card, CardSet, Contract, PublicPartner, Seat, Suit};

use crate::rule_v0::{Table, normal_play, points};
use crate::view::BotView;

/// The metadata `format` of its weight files.
pub const FORMAT: &str = "tarok-light";
/// The numbers that all cards of a decision share, and those of one card.
pub const SHARED: usize = 14;
pub const OWN: usize = 10;
/// The sizes of the fields: [`SHARED`] of them, then [`OWN`].
const SIZES: [usize; SHARED + OWN] = [
    64, 108, 64, 52, 23, 64, 48, 55, 27, 24, 24, 16, 32, 16, // shared
    864, 960, 80, 1070, 18, 32, 120, 432, 101, 36, // of a card
];
/// All numbers: the rows of the first layer.
pub const NUMBERS: usize = total(SIZES.len());

const fn total(fields: usize) -> usize {
    let (mut sum, mut i) = (0, 0);
    while i < fields {
        sum += SIZES[i];
        i += 1;
    }
    sum
}

const STARTS: [usize; SIZES.len()] = {
    let mut out = [0; SIZES.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = total(i);
        i += 1;
    }
    out
};

/// What the light player is asked at one decision.
#[derive(Clone, Debug)]
pub struct Question {
    pub cards: [Card; 12],
    pub n: usize,
    pub shared: [u16; SHARED],
    pub own: [[u16; OWN]; 12],
    /// The place of `rule-v0`'s card in `cards`.
    pub rule: usize,
}

/// The side of another seat, as this one knows it: 0 its own, 1 the other,
/// 2 not known.
fn side(t: &Table<'_>, seat: Seat) -> usize {
    match (t.own.knows_side_of(seat), t.own.knows_side_of(t.seat)) {
        (Some(a), Some(b)) => usize::from(a != b),
        _ => 2,
    }
}

fn kind(card: Card) -> CardSet {
    card.suit().map_or(CardSet::TAROKS, CardSet::suit)
}

/// The place of a kind in a list of voids: the suits, then the taroks.
fn place(card: Card) -> usize {
    card.suit().map_or(4, |s| usize::from(s.index()))
}

/// Which seats have shown that they lack a kind, a bit per seat.
fn voids(t: &Table<'_>) -> [u8; 5] {
    let mut out = [0u8; 5];
    let mut see = |leader: Seat, cards: &[Card]| {
        let Some(&led) = cards.first() else { return };
        for (i, &card) in cards.iter().enumerate().skip(1) {
            if card.suit() != led.suit() {
                let bit = 1 << leader.plus(i).index();
                out[place(led)] |= bit;
                if !card.is_tarok() {
                    out[4] |= bit;
                }
            }
        }
    };
    for trick in t.public.tricks() {
        see(trick.leader, &trick.cards);
    }
    see(t.leader, t.trick);
    out
}

/// The question of the decision of `view`. `None` outside card play, with one
/// legal card, and in the contracts it does not play.
pub fn question(view: &BotView<'_>) -> Option<Question> {
    use Contract::{BarvniValat, Berac, Klop, OdprtiBerac};
    let contract = view.public().contract()?;
    if view.legal().len() < 2 || matches!(contract, Klop | Berac | OdprtiBerac | BarvniValat) {
        return None;
    }
    let t = Table::new(view)?;
    let rule = normal_play(&t)?;
    let Action::Play(rule_card) = rule.action else {
        return None;
    };
    let rule_line = usize::from(rule.line?.clamp(19, 27) - 19);
    let public = t.public;
    let declarer = public.declarer()?;
    let called = public.called_suit();
    let at = t.trick.len();
    let lead = usize::from(at == 0);

    // ---- what all cards share
    let role = match (declarer == t.seat, t.own.knows_side_of(t.seat)) {
        (true, _) => 0,
        (_, Some(true)) => 1,
        (_, Some(false)) => 2,
        _ => 3,
    };
    let calls = usize::from(contract.calls_king());
    let partner_known = usize::from(!matches!(public.partner(), PublicPartner::NotKnown));
    let next: [usize; 3] = std::array::from_fn(|i| side(&t, t.seat.plus(i + 1)));
    let trick_points: usize = t.trick.iter().map(|&c| usize::from(points(c))).sum();
    let (holder, holding) = if at == 0 {
        (0, 54)
    } else {
        let (seat, card) = t.winner();
        (1 + side(&t, seat), usize::from(card.index()))
    };
    let own_taroks = (t.hand & CardSet::TAROKS).len() as usize;
    let unseen_taroks = (t.unseen & CardSet::TAROKS).len() as usize;
    let voids = voids(&t);
    // Of the seats that still play to this trick: those without the kind.
    let lacking = |kind: usize, foe: bool| {
        (0..3 - at)
            .filter(|&i| (next[i] == 1) == foe)
            .filter(|&i| voids[kind] & (1 << t.seat.plus(i + 1).index()) != 0)
            .count()
    };
    let led = t.trick.first().copied();
    let led_kind = match led {
        None => 0,
        Some(c) if c.is_tarok() => 1,
        Some(c) if c.suit() == called => 2,
        Some(_) => 3,
    };
    let trick = public.tricks().len().min(11);
    let whereabouts = |card: Card| {
        if t.hand.contains(card) {
            0
        } else if t.unseen.contains(card) {
            1
        } else {
            2
        }
    };
    let mut won = [0usize; 2];
    for trick in public.tricks() {
        let side = side(&t, trick.winner);
        if side < 2 {
            won[side] += trick
                .cards
                .iter()
                .map(|&c| usize::from(points(c)))
                .sum::<usize>();
        }
    }
    let king = match public.called_king() {
        None => 0,
        Some(_) if public.called_king_played() => 3,
        Some(k) if t.hand.contains(k) => 2,
        Some(_) => 1,
    };
    let led_place = led.map(place);
    let follows = led.is_some_and(|c| !(t.hand & kind(c)).is_empty());
    let shared = [
        ((role * 2 + calls) * 2 + partner_known) * 4 + at,
        ((next[0] * 3 + next[1]) * 3 + next[2]) * 4 + at,
        holder * 16 + trick_points.min(15),
        own_taroks.min(12) * 4 + role,
        unseen_taroks.min(22),
        led_place.map_or(0, |k| {
            (led_kind * 4 + lacking(k, true)) * 4 + lacking(k, false)
        }),
        trick * 4 + role,
        holding,
        (whereabouts(Card::SKIS) * 3 + whereabouts(Card::MOND)) * 3 + whereabouts(Card::PAGAT),
        (won[0] / 5).min(23),
        (won[1] / 5).min(23),
        king * 4 + led_kind,
        led_place.map_or(0, |_| lacking(4, true) * 4 + lacking(4, false)) * 2
            + usize::from(follows),
        // How many suits the seat still holds, and whether it may choose.
        Suit::ALL
            .iter()
            .filter(|&&s| !(t.hand & CardSet::suit(s)).is_empty())
            .count()
            .min(3)
            * 4
            + contract_class(contract),
    ];

    // ---- what each card is
    let mut led_before = [false; 5];
    for trick in public.tricks() {
        led_before[place(trick.cards[0])] = true;
    }
    let mut question = Question {
        cards: [Card::SKIS; 12],
        n: 0,
        shared: std::array::from_fn(|i| (STARTS[i] + shared[i]) as u16),
        own: [[0; OWN]; 12],
        rule: 0,
    };
    for card in t.legal.iter() {
        let same = kind(card);
        let (held, unseen) = (t.hand & same, t.unseen & same);
        let higher = unseen.iter().filter(|u| u.index() > card.index()).count();
        let legal = t.legal & same;
        let worth = usize::from(points(card)) - 1;
        let wins = usize::from(at == 0 || t.wins_now(card));
        let tarok = card.is_tarok();
        let lowest = legal.iter().all(|c| c.index() >= card.index());
        let highest = legal.iter().all(|c| c.index() <= card.index());
        let card_kind = match card.suit() {
            None => 0,
            s if s == called => 1,
            Some(_) => 2,
        };
        let against_rule = if card == rule_card {
            0
        } else if card.suit() != rule_card.suit() {
            1
        } else if card.index() < rule_card.index() {
            2
        } else {
            3
        };
        let index = usize::from(card.index());
        let bucket = [0, 1, 1, 1, 2, 2, 3, 3, 4, 4, 4, 5, 5, 5, 5, 5][trick_points.min(15)];
        let own = [
            (index * 4 + at) * 4 + holder,
            (((wins * 4 + at) * 4 + holder) * 6 + bucket) * 5 + worth,
            ((usize::from(higher == 0) * 2 + usize::from(tarok)) * 5 + worth) * 4 + at,
            if tarok {
                810 + ((held.len() as usize).min(12) * 10 + higher.min(9)) * 2 + lead
            } else {
                (((held.len() as usize).min(8) * 9 + (unseen.len() as usize).min(8)) * 5 + worth)
                    * 2
                    + lead
            },
            rule_line * 2 + usize::from(card == rule_card),
            ((usize::from(lowest) * 2 + usize::from(highest)) * 2 + wins) * 4 + holder,
            ((((card_kind * 2 + usize::from(lacking(place(card), true) > 0)) * 2
                + usize::from(lacking(place(card), false) > 0))
                * 5)
                + worth)
                * 2
                + lead,
            (role * 54 + index) * 2 + lead,
            if tarok {
                100
            } else {
                ((usize::from(led_before[place(card)]) * 5 + higher.min(4)) * 5 + worth) * 2 + lead
            },
            against_rule * 9 + rule_line,
        ];
        let n = question.n;
        if card == rule_card {
            question.rule = n;
        }
        question.cards[n] = card;
        question.own[n] = std::array::from_fn(|i| (STARTS[SHARED + i] + own[i]) as u16);
        question.n += 1;
    }
    Some(question)
}

/// 0 with a called king, 1 solo with a talon, 2 solo brez, 3 valat.
fn contract_class(contract: Contract) -> usize {
    match contract {
        Contract::SoloBrez => 2,
        Contract::Valat => 3,
        c if c.calls_king() => 0,
        _ => 1,
    }
}

/// The widest first layer a file may have.
const WIDEST: usize = 128;

#[derive(Clone, Debug)]
pub struct Light {
    /// The first layer by number: a row of `width` each.
    first: Vec<f32>,
    bias: Vec<f32>,
    /// The second layer, by rows, and the last one.
    second: Vec<f32>,
    second_bias: Vec<f32>,
    last: Vec<f32>,
}

impl Light {
    /// Reads a file written by `src/train/tarok_train/light.py`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Light, NetError> {
        let file = weights::parse(bytes).map_err(|e| NetError::Format(e.0))?;
        if file.metadata.get("format").map(String::as_str) != Some(FORMAT) {
            return Err(NetError::Format(format!("not a {FORMAT} file")));
        }
        let size = |name: &str| {
            (file.tensors.get(name))
                .and_then(|t| t.shape().first().copied())
                .ok_or_else(|| NetError::Missing(name.into()))
        };
        let get = |name: &str, shape: &[usize]| {
            let t = (file.tensors.get(name)).ok_or_else(|| NetError::Missing(name.into()))?;
            if t.shape() != shape {
                return Err(NetError::Shape {
                    name: name.into(),
                    expected: shape.to_vec(),
                    found: t.shape().to_vec(),
                });
            }
            Ok(t.to_f32())
        };
        let (width, hidden) = (size("bias")?, size("second.bias")?);
        if width == 0 || width > WIDEST || hidden == 0 || hidden > WIDEST {
            return Err(NetError::Format(format!("layers of {width} and {hidden}")));
        }
        Ok(Light {
            first: get("first.weight", &[NUMBERS, width])?,
            bias: get("bias", &[width])?,
            second: get("second.weight", &[hidden, width])?,
            second_bias: get("second.bias", &[hidden])?,
            last: get("last.weight", &[hidden])?,
        })
    }

    fn add(&self, numbers: &[u16], h: &mut [f32]) {
        let n = h.len();
        for &i in numbers {
            let i = usize::from(i);
            for (o, w) in h.iter_mut().zip(&self.first[i * n..(i + 1) * n]) {
                *o += w;
            }
        }
    }

    /// The answer for each card of `question`; only their order matters.
    pub fn answers(&self, question: &Question) -> [f32; 12] {
        let width = self.bias.len();
        let mut shared = [0f32; WIDEST];
        let shared = &mut shared[..width];
        shared.copy_from_slice(&self.bias);
        self.add(&question.shared, shared);
        let mut out = [f32::NEG_INFINITY; 12];
        for (out, own) in out.iter_mut().zip(&question.own[..question.n]) {
            let mut h = [0f32; WIDEST];
            let h = &mut h[..width];
            h.copy_from_slice(shared);
            self.add(own, h);
            h.iter_mut().for_each(|v| *v = v.max(0.0));
            let rows = self.second.chunks_exact(width);
            *out = (rows.zip(&self.second_bias).zip(&self.last))
                .map(|((row, b), last)| last * (dot(row, h) + b).max(0.0))
                .sum();
        }
        out
    }

    /// The place of the card it plays; the first of equals.
    pub fn best(&self, question: &Question) -> usize {
        let answers = self.answers(question);
        (1..question.n).fold(
            0,
            |best, i| if answers[i] > answers[best] { i } else { best },
        )
    }

    /// The card it plays. `None` where [`question`] has none.
    pub fn card(&self, view: &BotView<'_>) -> Option<Action> {
        let question = question(view)?;
        Some(Action::Play(question.cards[self.best(&question)]))
    }
}

/// Eight sums side by side, which the compiler turns into lanes.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0f32; 8];
    let (x, y) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f32 = (x.remainder().iter().zip(y.remainder()))
        .map(|(x, y)| x * y)
        .sum();
    for (x, y) in x.zip(y) {
        for i in 0..8 {
            sums[i] += x[i] * y[i];
        }
    }
    sums.iter().sum::<f32>() + rest
}

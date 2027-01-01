//! The network bot `net` (spec 022): a released network plays a seat.
//!
//! It reads only its [`BotView`], as every bot (spec 011, criterion 4): the
//! engine's encoder writes the seat's tokens, state and mask from the views
//! (spec 022, criterion 1). It runs the cached forward pass of spec 020
//! and draws one action from the softmax of the masked logits (D188 A).
//!
//! The draw is the same natively and in WASM: the uniform number comes from
//! SplitMix64 on the bot's key, and the exponential is computed here from
//! additions, multiplications and divisions only, which IEEE 754 rounds
//! the same everywhere. So the arena measures the app's exact bot.
//!
//! [`Model`] and [`SeatAgent`] moved here from `tarok-wasm` (spec 020,
//! `agent.rs`), so the arena and the app share them.

use std::sync::Arc;

use tarok_engine::encode::{
    self, CANONICAL_VERSION, MAX_TOKENS, N_ACTIONS, STATE_FEATURES, SuitOrder, TOKEN_FIELDS, suits,
    write_mask_legal,
};
use tarok_engine::game::{PrivateView, PublicView};
use tarok_engine::net::belief::BeliefNet;
use tarok_engine::net::{Cache, NetError, Network, Outputs, Step};
use tarok_engine::{Action, ActionSet, Phase};

use crate::finisher::Finisher;
use crate::light::Light;
use crate::likely_hands::Likely;
use crate::model_rules::{ModelRules, write_rule_inputs};
use crate::one_decision::OneDecision;
use crate::play_choice::{
    AGENT_AHEAD, AHEAD, LIKELY, PlayChoice, REDRAWS, agent_card, agent_choice, choose_ahead,
    choose_card_exact, choose_card_likely, choose_card_tuned, choose_card_with,
};
use crate::random::{Key, mix};
use crate::view::{Bot, BotView, Choice};

/// 160 + 160 + 10 + 4 + 216: logits, q, value, partner, cards.
pub const OUTPUT_LEN: usize = 550;

/// The outputs as one array: logits (160, -inf at illegal slots), q (160),
/// value (10), partner (4), cards (54 × 4, card-major).
pub fn pack(o: &Outputs) -> Vec<f32> {
    let mut v = Vec::with_capacity(OUTPUT_LEN);
    v.extend_from_slice(&o.logits);
    v.extend_from_slice(&o.q);
    v.extend_from_slice(&o.value);
    v.extend_from_slice(&o.partner);
    v.extend_from_slice(&o.cards);
    v
}

/// What a seat sees at its decision, as the network reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    /// 128 tokens of 5 fields.
    pub tokens: Vec<i16>,
    pub n_tokens: usize,
    pub state: Vec<f32>,
    pub mask: Vec<bool>,
}

/// The observation of the seat of `own`, from the public view, its private
/// view and its legal set (empty when it is not to act). It writes what
/// `encode::write_tokens`, `write_state` and `write_mask` write from the
/// game (spec 022, criterion 1).
pub fn observe_views(
    public: PublicView<'_>,
    own: PrivateView<'_>,
    legal: ActionSet,
) -> Observation {
    let mut tokens = vec![0i16; MAX_TOKENS * TOKEN_FIELDS];
    let n_tokens = encode::write_tokens_views(public, own.seat(), &mut tokens);
    let mut state = vec![0f32; STATE_FEATURES];
    encode::write_state_views(public, own, &mut state);
    let mut mask = vec![false; N_ACTIONS];
    write_mask_legal(legal, &mut mask);
    Observation {
        tokens,
        n_tokens,
        state,
        mask,
    }
}

/// The observation of the seat to act, from its bot view.
pub fn observe(view: &BotView<'_>) -> Observation {
    observe_views(view.public(), view.own(), view.legal())
}

/// The suit order a network of encoding `version` reads for the seat of
/// `own`: the seat's canonical order for version 2 (spec 034), the
/// identity for version 1.
pub fn order_for(version: u32, public: PublicView<'_>, own: PrivateView<'_>) -> SuitOrder {
    if version == CANONICAL_VERSION {
        SuitOrder::from_hand(encode::dealt_hand(public, own))
    } else {
        SuitOrder::IDENTITY
    }
}

/// [`observe_views`] in the suit order `order` (spec 034).
pub fn observe_views_in(
    public: PublicView<'_>,
    own: PrivateView<'_>,
    legal: ActionSet,
    order: SuitOrder,
) -> Observation {
    let mut o = observe_views(public, own, legal);
    if order != SuitOrder::IDENTITY {
        suits::canonical_tokens(order, &mut o.tokens, o.n_tokens);
        suits::canonical_state(order, &mut o.state);
        suits::canonical_mask(order, &mut o.mask);
    }
    o
}

/// Packed outputs of a network that read the order `order`, put back by
/// real slot and real card: logits and q by slot, cards by card. Value and
/// partner do not depend on the suits.
pub fn real_outputs(order: SuitOrder, out: &mut [f32]) {
    if order == SuitOrder::IDENTITY {
        return;
    }
    suits::real_slot_values(order, &mut out[..N_ACTIONS]);
    suits::real_slot_values(order, &mut out[N_ACTIONS..2 * N_ACTIONS]);
    suits::real_card_rows(order, &mut out[OUTPUT_LEN - 216..], 4);
}

/// The observation a network reads at a decision (spec 036, criterion 18):
/// [`observe_views_in`] with the rule inputs of the rules the model sees
/// ([`ModelRules::seen`]), over the actions it may choose
/// ([`ModelRules::choosable`]): slots 10 and 89 are out of the mask unless
/// it takes the switch. The game's legal actions still follow the rules in
/// force.
pub fn observe_for(
    rules: &ModelRules,
    public: PublicView<'_>,
    own: PrivateView<'_>,
    legal: ActionSet,
    order: SuitOrder,
) -> Observation {
    let mut o = observe_views_in(public, own, rules.choosable(legal), order);
    // The rule slots are not moved by the suit order (spec 036 part 2).
    write_rule_inputs(rules.seen(public.rules()), &mut o.state);
    o
}

/// A loaded network.
pub struct Model {
    net: Network,
    rules: ModelRules,
    home_suits: bool,
    belief: Option<BeliefNet>,
    finisher: Option<Arc<Finisher>>,
    light: Option<Arc<Light>>,
}

impl Model {
    /// A network from a weight file. Its rule lists come from the metadata
    /// (spec 036, criterion 15); a file without them holds the Default.
    pub fn from_bytes(bytes: &[u8]) -> Result<Model, NetError> {
        let net = Network::from_bytes(bytes)?;
        let rules = ModelRules::from_metadata(net.metadata()).map_err(NetError::Format)?;
        Ok(Model {
            net,
            rules,
            home_suits: false,
            belief: None,
            finisher: None,
            light: None,
        })
    }

    /// The same network with a second one that guesses the hidden cards
    /// (spec 044, part 2): the draws of the search fit that guess in place
    /// of the network's own. It has learned the
    /// suits as [`Model::with_home_suits`] reads them, so the model must
    /// read them so too.
    pub fn with_belief(mut self, bytes: &[u8]) -> Result<Model, NetError> {
        self.belief = Some(BeliefNet::from_bytes(bytes)?);
        Ok(self)
    }

    /// The same network with one that says how a drawn deal ends
    /// ([`crate::finisher`]).
    pub fn with_finisher(mut self, bytes: &[u8]) -> Result<Model, NetError> {
        self.finisher = Some(Arc::new(Finisher::from_bytes(bytes)?));
        Ok(self)
    }

    /// The same network with a light player that plays the drawn deals of the
    /// search to their end in place of `rule-v0` ([`crate::light`]).
    pub fn with_light(mut self, bytes: &[u8]) -> Result<Model, NetError> {
        self.light = Some(Arc::new(Light::from_bytes(bytes)?));
        Ok(self)
    }

    /// See [`Model::with_light`].
    pub fn light(&self) -> Option<&Arc<Light>> {
        self.light.as_ref()
    }

    /// See [`Model::with_finisher`].
    pub fn finisher(&self) -> Option<&Arc<Finisher>> {
        self.finisher.as_ref()
    }

    /// See [`Model::with_belief`].
    pub fn belief(&self) -> Option<&BeliefNet> {
        self.belief.as_ref()
    }

    /// The same network, reading the called suit as pik (spec 040, part 2).
    /// `tarok-c1` and its fine-tunes called pik in nearly every deal they
    /// learned from, so that is the suit they know as the called one. The
    /// rules treat the suits alike. Only for encoding version 1: version 2
    /// has its own order, and there this changes nothing.
    pub fn with_home_suits(mut self) -> Model {
        self.home_suits = self.encoding_version() != CANONICAL_VERSION;
        self
    }

    /// See [`Model::with_home_suits`].
    pub fn home_suits(&self) -> bool {
        self.home_suits
    }

    /// What the network was trained on and what was measured.
    pub fn rules(&self) -> &ModelRules {
        &self.rules
    }

    pub fn network(&self) -> &Network {
        &self.net
    }

    /// The encoding the network reads: 1, or 2 (spec 034).
    pub fn encoding_version(&self) -> u32 {
        self.net.encoding_version()
    }

    /// One decision from its whole prefix.
    pub fn prefix(
        &self,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<Vec<f32>, NetError> {
        Ok(pack(
            &self.net.forward_prefix(tokens, n_tokens, state, mask)?,
        ))
    }

    pub fn new_seat(&self) -> SeatAgent {
        SeatAgent {
            cache: self.net.new_cache(),
            order: SuitOrder::IDENTITY,
        }
    }
}

/// One seat's agent: the cache of its tokens in the current deal.
#[derive(Clone)]
pub struct SeatAgent {
    cache: Cache,
    /// The suit order the cached tokens were read in.
    order: SuitOrder,
}

impl SeatAgent {
    /// From here on the seat reads in `order`. Tokens read in another one
    /// are dropped.
    pub(crate) fn read_in(&mut self, order: SuitOrder) {
        if order != self.order {
            self.cache.clear();
            self.order = order;
        }
    }

    pub fn step(
        &mut self,
        model: &Model,
        tokens: &[i16],
        n_tokens: usize,
        state: &[f32],
        mask: &[bool],
    ) -> Result<Vec<f32>, NetError> {
        Ok(pack(&model.net.step(
            &mut self.cache,
            tokens,
            n_tokens,
            state,
            mask,
        )?))
    }

    pub fn len(&self) -> usize {
        self.cache.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cache.is_empty()
    }

    /// Keeps the first `n` tokens (review and undo).
    pub fn truncate(&mut self, n: usize) {
        self.cache.truncate(n);
    }

    /// A new deal.
    pub fn clear(&mut self) {
        self.cache.clear();
    }
}

/// One question for [`likeliest_many`]: the seat, what it sees and its
/// legal actions, both in the order `order`.
pub struct Asked<'a> {
    pub seat: &'a mut SeatAgent,
    pub seen: &'a Observation,
    pub order: SuitOrder,
    pub legal: ActionSet,
}

/// The most likely action of each seat, in real suits, as
/// [`crate::OneDecision::most_likely`] gives it; all seats answered at once.
pub fn likeliest_many(model: &Model, asked: &mut [Asked<'_>]) -> Result<Vec<Action>, NetError> {
    let mut steps: Vec<Step<'_>> = (asked.iter_mut())
        .map(|a| {
            a.seat.read_in(a.order);
            Step {
                cache: &mut a.seat.cache,
                tokens: &a.seen.tokens,
                n_tokens: a.seen.n_tokens,
                state: &a.seen.state,
                mask: &a.seen.mask,
            }
        })
        .collect();
    let outputs = model.net.step_many(&mut steps)?;
    Ok((outputs.iter().zip(asked))
        .map(|(o, a)| {
            let slot = most_likely(&o.logits, a.legal);
            a.order
                .real_action(Action::from_slot(slot).expect("a legal slot is an action"))
        })
        .collect())
}

/// e^x for x ≤ 0, from +, ×, ÷ and exact scaling only, so native and WASM
/// give the same bits. x = k·ln 2 + r with |r| ≤ ln 2 / 2; e^r by its
/// Taylor series to the 13th power (relative error below 1e-15); then
/// times 2^k, built from the exponent bits.
pub fn exp_neg(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x < -708.0 {
        return 0.0;
    }
    const LN2_HI: f64 = 6.931_471_803_691_238e-1;
    const LN2_LO: f64 = 1.908_214_929_270_587_7e-10;
    let k = (x / std::f64::consts::LN_2 - 0.5).ceil();
    let r = (x - k * LN2_HI) - k * LN2_LO;
    let mut term = 1.0f64;
    let mut sum = 1.0f64;
    for n in 1..=13 {
        term = term * r / f64::from(n);
        sum += term;
    }
    // k is in -1022..=0 here, so 2^k is a normal number.
    let scale = f64::from_bits(((1023 + k as i64) as u64) << 52);
    sum * scale
}

/// The uniform number in [0, 1) of decision `n` of a stream: 53 bits of
/// SplitMix64.
pub fn uniform(stream: u64, n: u64) -> f64 {
    let x = mix(mix(stream ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ 0x0D2A_F000_0000_0022);
    (x >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// The probabilities of the legal slots, in rising slot order: the softmax
/// of the masked logits, in f64 with [`exp_neg`].
pub fn probabilities(logits: &[f32], legal: ActionSet) -> Vec<(usize, f64)> {
    let slots: Vec<usize> = legal.iter().map(Action::slot).collect();
    let max = slots
        .iter()
        .map(|&s| f64::from(logits[s]))
        .fold(f64::NEG_INFINITY, f64::max);
    let weights: Vec<f64> = slots
        .iter()
        .map(|&s| exp_neg(f64::from(logits[s]) - max))
        .collect();
    let total: f64 = weights.iter().sum();
    slots
        .into_iter()
        .zip(weights)
        .map(|(s, w)| (s, w / total))
        .collect()
}

/// The slot drawn with the uniform number `u`: the first legal slot, in
/// rising order, where the running sum of the weights passes u × total.
pub fn draw(logits: &[f32], legal: ActionSet, u: f64) -> usize {
    draw_from(&probabilities(logits, legal), u)
}

/// The draw's loop over probabilities in rising slot order.
fn draw_from(p: &[(usize, f64)], u: f64) -> usize {
    let mut sum = 0.0;
    for &(slot, prob) in p {
        sum += prob;
        if u < sum {
            return slot;
        }
    }
    // u is below 1 and the sum is 1 up to rounding: the last slot that can
    // be drawn. At a small T a slot's weight can be 0 (review of part 1b).
    p.iter()
        .rev()
        .find(|&&(_, prob)| prob > 0.0)
        .or(p.last())
        .expect("a legal action")
        .0
}

/// The largest temperature, in hundredths: T = 10 (spec 032, criterion 23).
pub const MAX_TEMPERATURE_HUNDREDTHS: u16 = 1_000;

/// The probabilities of the legal slots at temperature T = `hundredths` /
/// 100, in rising slot order: the softmax of logits / T (spec 032, reading
/// 5). The weight is `exp_neg((logit − max) / T)`, never above 0, so no T
/// gives NaN; `powf` is not used, so native code and WASM give the same
/// bits. At T = 1 the division is exact and the result is [`probabilities`].
/// T = 0 has no softmax; it is [`most_likely`].
pub fn tempered_probabilities(
    logits: &[f32],
    legal: ActionSet,
    hundredths: u16,
) -> Vec<(usize, f64)> {
    assert!(hundredths > 0, "T = 0 is the most likely slot");
    let t = f64::from(hundredths) / 100.0;
    let slots: Vec<usize> = legal.iter().map(Action::slot).collect();
    let max = slots
        .iter()
        .map(|&s| f64::from(logits[s]))
        .fold(f64::NEG_INFINITY, f64::max);
    let weights: Vec<f64> = slots
        .iter()
        .map(|&s| exp_neg((f64::from(logits[s]) - max) / t))
        .collect();
    let total: f64 = weights.iter().sum();
    slots
        .into_iter()
        .zip(weights)
        .map(|(s, w)| (s, w / total))
        .collect()
}

/// The slot drawn with `u` at temperature `hundredths` / 100, by the loop
/// of [`draw`]. T = 0 takes the most likely slot.
pub fn draw_tempered(logits: &[f32], legal: ActionSet, u: f64, hundredths: u16) -> usize {
    if hundredths == 0 {
        return most_likely(logits, legal);
    }
    draw_from(&tempered_probabilities(logits, legal, hundredths), u)
}

/// T in hundredths from `0` to `10`, with at most two decimals and no sign
/// or exponent: `0.5`, `0.50`, `2.05`. Anything else is `None`.
fn parse_hundredths(text: &str) -> Option<u16> {
    let (whole, frac) = match text.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (text, None),
    };
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || whole.len() > 2 {
        return None;
    }
    let mut value = whole.parse::<u16>().ok()? * 100;
    if let Some(f) = frac {
        if !digits(f) || f.len() > 2 {
            return None;
        }
        let f = if f.len() == 1 {
            f.parse::<u16>().ok()? * 10
        } else {
            f.parse::<u16>().ok()?
        };
        value += f;
    }
    (value <= MAX_TEMPERATURE_HUNDREDTHS).then_some(value)
}

/// T in hundredths as the shortest decimal: 50 is `0.5`, 205 is `2.05`.
fn format_hundredths(hundredths: u16) -> String {
    let (whole, frac) = (hundredths / 100, hundredths % 100);
    match frac {
        0 => format!("{whole}"),
        f if f % 10 == 0 => format!("{whole}.{}", f / 10),
        f => format!("{whole}.{f:02}"),
    }
}

/// The most likely legal slot; a tie goes to the lowest slot (spec 032,
/// reading 2).
pub fn most_likely(logits: &[f32], legal: ActionSet) -> usize {
    let mut best: Option<(usize, f32)> = None;
    for action in legal.iter() {
        let s = action.slot();
        debug_assert!(logits[s].is_finite(), "a legal logit is finite");
        if best.is_none_or(|(_, l)| logits[s] > l) {
            best = Some((s, logits[s]));
        }
    }
    best.expect("a legal action").0
}

/// The slot drawn with `u` after the legal slots with probability under
/// `floor` are dropped; the rest keep their proportions. With none left,
/// the most likely slot (spec 032, reading 3).
pub fn draw_above(logits: &[f32], legal: ActionSet, u: f64, floor: f64) -> usize {
    let kept: Vec<(usize, f64)> = probabilities(logits, legal)
        .into_iter()
        .filter(|&(_, p)| p >= floor)
        .collect();
    if kept.is_empty() {
        return most_likely(logits, legal);
    }
    let total: f64 = kept.iter().map(|x| x.1).sum();
    let mut sum = 0.0;
    for &(slot, p) in &kept {
        sum += p;
        if u * total < sum {
            return slot;
        }
    }
    kept.last().expect("a kept slot").0
}

/// How a net bot picks its action from the policy (spec 032, D204).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChoiceRule {
    /// Drawn from the policy in every phase (D188 A).
    #[default]
    Draw,
    /// The most likely action before the first card, drawn in card play
    /// (D204).
    LikelyBeforePlay,
    /// The most likely action in every phase.
    LikelyEverywhere,
    /// Drawn after the actions under 10% are dropped.
    DropUnder10,
    /// The most likely action before the first card; in card play drawn at
    /// temperature T, held in hundredths (spec 032 part 1b, D218). T = 0
    /// plays as `LikelyEverywhere`, T = 1 as `LikelyBeforePlay`. Not in
    /// [`ChoiceRule::ALL`].
    Tempered(u16),
    /// The most likely action before the first card; in card play the
    /// network proposes and redrawn hands decide ([`crate::play_choice`],
    /// spec 040). Not in [`ChoiceRule::ALL`].
    Search,
    /// `Search` with this number of draws in place of [`REDRAWS`] (D343). Not
    /// in [`ChoiceRule::ALL`].
    SearchWith(u16),
    /// `Search` on draws that fit the network's guess (spec 044): the pool,
    /// at least [`REDRAWS`], and the power a in hundredths. Not in
    /// [`ChoiceRule::ALL`].
    Likely(u16, u16),
    /// `Likely` with the number of draws taken from the pool and the weight
    /// of the network's opinion in hundredths ([`crate::play_choice::LAMBDA`]),
    /// for measurements. Not in [`ChoiceRule::ALL`].
    Tuned {
        pool: u16,
        power: u16,
        draws: u16,
        lambda: u16,
    },
    /// What the app's agent does, [`agent_card`]: which search it is depends
    /// on the model ([`ChoiceRule::agent_of`]). Matches name that search
    /// itself. Not in [`ChoiceRule::ALL`].
    Agent,
    /// The app's agent, and a search before the first card too (spec 047,
    /// [`choose_ahead`]): the phases as bits, the hands, and the weight of the
    /// network's opinion there in hundredths. Not in [`ChoiceRule::ALL`].
    Ahead { phases: u8, draws: u16, lambda: u16 },
    /// `Search` on hands drawn straight from the network's guess (spec 046):
    /// the power a in hundredths, the draws, and the weight of the network's
    /// opinion in hundredths. Not in [`ChoiceRule::ALL`].
    Exact { power: u16, draws: u16, lambda: u16 },
}

impl ChoiceRule {
    /// The rule of the app's strongest step: [`ChoiceRule::Agent`].
    pub const AGENT: ChoiceRule = ChoiceRule::Agent;

    /// The rule that [`ChoiceRule::Agent`] is for `model`, by its own name:
    /// `ahead-td-256-1` with a belief network (spec 047; its cards are those
    /// of `exact-0.67-128-2`, spec 046), else `likely-512-0.5` (D384).
    pub fn agent_of(model: &Model) -> ChoiceRule {
        if model.belief().is_some() {
            let (phases, draws, lambda) = AGENT_AHEAD;
            ChoiceRule::Ahead {
                phases,
                draws: draws as u16,
                lambda: (lambda * 100.0).round() as u16,
            }
        } else {
            ChoiceRule::Likely(LIKELY.pool as u16, LIKELY.hundredths)
        }
    }

    pub const ALL: [ChoiceRule; 4] = [
        ChoiceRule::Draw,
        ChoiceRule::LikelyBeforePlay,
        ChoiceRule::LikelyEverywhere,
        ChoiceRule::DropUnder10,
    ];

    /// The name in the arena's files: `tempered-0.5` for a temperature,
    /// one name for one T.
    pub fn name(self) -> String {
        match self {
            ChoiceRule::Draw => "draw".into(),
            ChoiceRule::LikelyBeforePlay => "likely-before-play".into(),
            ChoiceRule::LikelyEverywhere => "likely-everywhere".into(),
            ChoiceRule::DropUnder10 => "drop-under-10".into(),
            ChoiceRule::Tempered(t) => format!("tempered-{}", format_hundredths(t)),
            ChoiceRule::Search => "search".into(),
            ChoiceRule::Agent => "agent".into(),
            ChoiceRule::Ahead {
                phases,
                draws,
                lambda,
            } => {
                let on = (AHEAD.iter().enumerate()).filter(|(i, _)| phases & (1 << i) != 0);
                let letters: String = on.map(|(_, (letter, _))| letter).collect();
                format!("ahead-{letters}-{draws}-{}", format_hundredths(lambda))
            }
            ChoiceRule::SearchWith(n) => format!("search-{n}"),
            ChoiceRule::Likely(pool, a) => format!("likely-{pool}-{}", format_hundredths(a)),
            ChoiceRule::Tuned {
                pool,
                power,
                draws,
                lambda,
            } => format!(
                "tuned-{pool}-{}-{draws}-{}",
                format_hundredths(power),
                format_hundredths(lambda)
            ),
            ChoiceRule::Exact {
                power,
                draws,
                lambda,
            } => format!(
                "exact-{}-{draws}-{}",
                format_hundredths(power),
                format_hundredths(lambda)
            ),
        }
    }

    /// The draws per card decision of a rule that searches.
    pub fn draws(self) -> Option<usize> {
        match self {
            ChoiceRule::Search
            | ChoiceRule::Agent
            | ChoiceRule::Ahead { .. }
            | ChoiceRule::Likely(..) => Some(REDRAWS),
            ChoiceRule::SearchWith(n) => Some(usize::from(n)),
            ChoiceRule::Tuned { draws, .. } | ChoiceRule::Exact { draws, .. } => {
                Some(usize::from(draws))
            }
            _ => None,
        }
    }

    /// The card of a rule that searches, at the decision of `view`. `None`
    /// under the other rules, outside the card play and with one legal card.
    pub fn card(self, decision: &OneDecision, view: &BotView<'_>) -> Option<PlayChoice> {
        let draws = self.draws()?;
        match self {
            ChoiceRule::Agent | ChoiceRule::Ahead { .. } => agent_card(decision, view),
            ChoiceRule::Likely(pool, hundredths) => {
                let pool = usize::from(pool);
                choose_card_likely(decision, view, draws, Likely { pool, hundredths })
            }
            ChoiceRule::Tuned {
                pool,
                power,
                lambda,
                ..
            } => {
                let likely = Likely {
                    pool: usize::from(pool),
                    hundredths: power,
                };
                choose_card_tuned(decision, view, draws, likely, f64::from(lambda) / 100.0)
            }
            ChoiceRule::Exact { power, lambda, .. } => {
                let [power, lambda] = [power, lambda].map(|x| f64::from(x) / 100.0);
                choose_card_exact(decision, view, draws, power, lambda)
            }
            _ => choose_card_with(decision, view, draws),
        }
    }

    /// A rule from its name. A temperature is `tempered:T` (the command
    /// line) or `tempered-T` (the files), T from 0 to 10 with at most two
    /// decimals. A fixed number of draws is `search:N` or `search-N`, draws
    /// that fit the guess are `likely:P:A` or `likely-P-A`.
    pub fn from_name(name: &str) -> Option<ChoiceRule> {
        if let Some(t) = name
            .strip_prefix("tempered:")
            .or_else(|| name.strip_prefix("tempered-"))
        {
            return parse_hundredths(t).map(ChoiceRule::Tempered);
        }
        if let Some(n) = name
            .strip_prefix("search:")
            .or_else(|| name.strip_prefix("search-"))
        {
            // One name for one number: no sign, no zero in front.
            return n
                .parse()
                .ok()
                .filter(|&k: &u16| k > 0 && k.to_string() == n)
                .map(ChoiceRule::SearchWith);
        }
        if let Some(rest) = name.strip_prefix("tuned-") {
            return tuned_from(rest).filter(|r| r.name() == name);
        }
        if let Some(rest) = name.strip_prefix("ahead-") {
            return ahead_from(rest).filter(|r| r.name() == name);
        }
        if let Some(rest) = name.strip_prefix("exact-") {
            return exact_from(rest).filter(|r| r.name() == name);
        }
        if let Some(rest) = name.strip_prefix("likely:") {
            return likely_from(rest.split_once(':')?);
        }
        if let Some(rest) = name.strip_prefix("likely-")
            && let Some(parts) = rest.split_once('-')
            && let Some(rule) = likely_from(parts)
        {
            return Some(rule);
        }
        ChoiceRule::ALL
            .into_iter()
            .chain([ChoiceRule::Search])
            .find(|r| r.name() == name)
    }
}

/// The four numbers of `tuned-P-A-N-L`.
fn tuned_from(rest: &str) -> Option<ChoiceRule> {
    let mut parts = rest.split('-');
    let mut next = || parts.next();
    let rule = ChoiceRule::Tuned {
        pool: next()?.parse().ok()?,
        power: parse_hundredths(next()?)?,
        draws: next()?.parse().ok().filter(|&n| n > 0)?,
        lambda: parse_hundredths(next()?)?,
    };
    let ChoiceRule::Tuned { pool, draws, .. } = rule else {
        unreachable!()
    };
    (next().is_none() && draws <= pool).then_some(rule)
}

/// The parts of `ahead-PHASES-N-L`.
fn ahead_from(rest: &str) -> Option<ChoiceRule> {
    let mut parts = rest.split('-');
    let letters = parts.next()?;
    let mut phases = 0;
    for letter in letters.chars() {
        phases |= 1 << AHEAD.iter().position(|&(l, _)| l == letter)?;
    }
    let rule = ChoiceRule::Ahead {
        phases,
        draws: parts.next()?.parse().ok().filter(|&n| n > 0)?,
        lambda: parse_hundredths(parts.next()?)?,
    };
    (parts.next().is_none() && phases != 0).then_some(rule)
}

/// The three numbers of `exact-A-N-L`.
fn exact_from(rest: &str) -> Option<ChoiceRule> {
    let mut parts = rest.split('-');
    let mut next = || parts.next();
    let rule = ChoiceRule::Exact {
        power: parse_hundredths(next()?)?,
        draws: next()?.parse().ok().filter(|&n| n > 0)?,
        lambda: parse_hundredths(next()?)?,
    };
    next().is_none().then_some(rule)
}

/// The pool and the power of `likely-P-A`.
fn likely_from((pool, power): (&str, &str)) -> Option<ChoiceRule> {
    let p: u16 = pool.parse().ok()?;
    (usize::from(p) >= REDRAWS && p.to_string() == pool)
        .then(|| parse_hundredths(power))?
        .map(|a| ChoiceRule::Likely(p, a))
}

/// The slot `rule` picks in `phase` with the uniform number `u`. `Search`
/// needs the view as well: here it gives the network's proposal.
pub fn choose(rule: ChoiceRule, phase: Phase, logits: &[f32], legal: ActionSet, u: f64) -> usize {
    match rule {
        ChoiceRule::Draw => draw(logits, legal, u),
        ChoiceRule::LikelyBeforePlay if phase == Phase::Play => draw(logits, legal, u),
        ChoiceRule::LikelyBeforePlay
        | ChoiceRule::LikelyEverywhere
        | ChoiceRule::Search
        | ChoiceRule::SearchWith(_)
        | ChoiceRule::Tuned { .. }
        | ChoiceRule::Exact { .. }
        | ChoiceRule::Agent
        | ChoiceRule::Ahead { .. }
        | ChoiceRule::Likely(..) => most_likely(logits, legal),
        ChoiceRule::DropUnder10 => draw_above(logits, legal, u, 0.10),
        ChoiceRule::Tempered(t) if phase == Phase::Play => draw_tempered(logits, legal, u, t),
        ChoiceRule::Tempered(_) => most_likely(logits, legal),
    }
}

/// The letter index of a net bot's stream: 2 ("NA") when it plays as A, 3
/// ("NB") as B. Letters A and B (0 and 1) stay the random bots' streams.
pub fn net_letter_index(key: Key) -> u64 {
    2 + key.letter.index() as u64
}

/// The network bot of one seat for one deal.
pub struct NetBot {
    model: Arc<Model>,
    seat: SeatAgent,
    stream: u64,
    decisions: u64,
    rule: ChoiceRule,
}

impl NetBot {
    /// A bot that draws from its policy (`ChoiceRule::Draw`).
    pub fn new(model: Arc<Model>, key: Key) -> NetBot {
        NetBot::with_rule(model, key, ChoiceRule::Draw)
    }

    /// A bot with the choice rule `rule` (spec 032).
    pub fn with_rule(model: Arc<Model>, key: Key, rule: ChoiceRule) -> NetBot {
        let seat = model.new_seat();
        NetBot {
            model,
            seat,
            stream: key.stream_with_letter(net_letter_index(key)),
            decisions: 0,
            rule,
        }
    }

    /// The bot's choice rule.
    pub fn rule(&self) -> ChoiceRule {
        self.rule
    }

    /// The bot's random stream: its key's stream at letter NA or NB.
    pub fn stream(&self) -> u64 {
        self.stream
    }

    /// The number of tokens in the seat's cache.
    pub fn cached(&self) -> usize {
        self.seat.len()
    }

    /// The outputs of the decision of `view`, by the cached path, by real
    /// slot and card. A version 2 network reads the seat's canonical suit
    /// order, and its outputs are put back (spec 034).
    pub fn outputs(&mut self, view: &BotView<'_>) -> Result<Vec<f32>, NetError> {
        Ok(OneDecision::cached(&self.model, &mut self.seat, view)?.outputs())
    }
}

impl Bot for NetBot {
    fn act(&mut self, view: &BotView<'_>) -> Choice {
        let decision = OneDecision::cached(&self.model, &mut self.seat, view)
            .expect("the network reads the engine's own encoding");
        // Every decision counts, so a draw in card play uses the same
        // uniform number under every rule (spec 032, reading 2).
        let u = uniform(self.stream, self.decisions);
        self.decisions += 1;
        let phase = view.public().phase();
        if let Some(card) = self.rule.card(&decision, view) {
            return Choice {
                action: card.action,
                line: None,
            };
        }
        if self.rule == ChoiceRule::Agent {
            return Choice {
                action: agent_choice(&decision, view),
                line: None,
            };
        }
        if let ChoiceRule::Ahead {
            phases,
            draws,
            lambda,
        } = self.rule
            && let Some(action) = choose_ahead(
                &decision,
                view,
                phases,
                usize::from(draws),
                f64::from(lambda) / 100.0,
            )
        {
            return Choice { action, line: None };
        }
        // The choice is made in the network's order, so a version 2 bot
        // chooses the same in a suit-permuted deal, draws and ties included
        // (spec 034). For version 1 the order is the identity.
        // Slots 10 and 89 only with the switch trained (spec 036, reading 16).
        Choice {
            action: decision.pick(|logits, legal| choose(self.rule, phase, logits, legal, u)),
            line: None,
        }
    }
}

/// Makes net bots of one model: in the arena, and in the app's table.
#[derive(Clone)]
pub struct NetMaker {
    pub model: Arc<Model>,
    /// The name in the arena's files, e.g.
    /// `net:models/tarok-c1:likely-before-play`.
    pub name: String,
    /// The bots' choice rule (spec 032).
    pub rule: ChoiceRule,
}

impl NetMaker {
    pub fn make(&self, key: Key) -> Box<dyn Bot> {
        Box::new(NetBot::with_rule(Arc::clone(&self.model), key, self.rule))
    }
}

#[cfg(test)]
mod tests {
    use super::draw_from;

    /// Review of spec 032 part 1b: when rounding leaves the running sum
    /// below u, the draw falls back to the last slot that can be drawn,
    /// never to a slot of probability 0.
    #[test]
    fn the_fallback_skips_a_slot_of_probability_zero() {
        let p = [(3, 0.5), (7, 0.499_999_999), (9, 0.0)];
        assert_eq!(draw_from(&p, 0.999_999_999_9), 7);
        assert_eq!(draw_from(&p, 0.25), 3);
        // Every slot drawable: the last one, as before.
        assert_eq!(
            draw_from(&[(1, 0.5), (2, 0.499_999_999)], 0.999_999_999_9),
            2
        );
    }
}

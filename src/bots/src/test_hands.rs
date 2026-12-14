//! E4: the fixed test hands (spec 033, criteria 8 and 9; D257).
//!
//! The hands are written in a text file (`tests/test_hands/hands.txt`), one
//! block per hand:
//!
//! ```text
//! ## T1 the talon packet that holds the called king
//! kind: talon pick
//! source: why the named action is best, or where it is from
//! dealer: 3
//! seat: 0
//! hand 0: XXI, XX, srce dama, ...      (the acting seat: all twelve cards)
//! hand 2: pik kralj                     (other seats: any cards they must hold)
//! talon: srce kralj, pik 7, ?, ?, ?, ?  (by position; ? is any card)
//! actions: pass, pass, pass, bid tri, king srce
//! best: packet 0
//! ```
//!
//! Actions: `pass`, `bid <contract>`, `king <suit>`, `packet <n>`, `raise`,
//! `discard <card>`, `announce <bonus>`, `kontra <target>`, `done`,
//! `round` (every seat says "done" until the round of announcements ends),
//! `play <seat>: <card>`. A card played is put in that seat's hand if no
//! line names it. A discard is not placed: the fill is drawn again until
//! the declarer holds it. The acting seat's dealt hand is written whole
//! (twelve cards; the builder refuses fewer). The cards no line names are
//! dealt at random (seeded by the hand's name) until every action replays
//! as legal; the redraw deals the hidden ones again anyway, so only what
//! the seat sees matters.
//!
//! Like the rest of the evaluation suite, this file builds and reads whole
//! games: it plays no seat.

use tarok_engine::{
    Action, Bonus, Card, CardSet, Contract, Deal, Game, Packet, Phase, Rules, Seat, Suit, Target,
};

use crate::decision_loss::Kind;
use crate::random::mix;

/// One hand as written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spec {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub source: String,
    pub dealer: Option<usize>,
    pub seat: Option<usize>,
    pub hands: [Vec<String>; 4],
    pub talon: Vec<String>,
    pub actions: Vec<String>,
    pub best: String,
    pub extra_contracts: bool,
}

/// One built test hand: the true game at the decision.
#[derive(Clone, Debug)]
pub struct TestHand {
    pub id: String,
    pub title: String,
    pub kind: Kind,
    pub source: String,
    pub game: Game,
    pub seat: Seat,
    pub best: Action,
}

fn kind_of(name: &str) -> Option<Kind> {
    Kind::ALL.into_iter().find(|k| {
        k.name() == name
            || k.name().trim_end_matches('s') == name
            || (name == "claim or kontra" && *k == Kind::Announcement)
    })
}

/// A card by its name: `I`..`XXI`, `skis`, `srce kralj`, `pik 7`.
pub fn card(name: &str) -> Option<Card> {
    let name = name.trim();
    Card::all().find(|c| c.to_string() == name)
}

fn suit(name: &str) -> Option<Suit> {
    Suit::ALL.into_iter().find(|s| {
        Card::court(*s, tarok_engine::Rank::Kralj)
            .to_string()
            .starts_with(name.trim())
    })
}

fn contract(name: &str) -> Option<Contract> {
    Contract::ALL
        .into_iter()
        .find(|c| c.to_string() == name.trim())
}

fn bonus(name: &str) -> Option<Bonus> {
    let all = [
        ("trula", Bonus::Trula),
        ("kralji", Bonus::Kralji),
        ("kralj ultimo", Bonus::KraljUltimo),
        ("pagat ultimo", Bonus::PagatUltimo),
        ("valat", Bonus::Valat),
    ];
    all.into_iter()
        .find(|(n, _)| *n == name.trim())
        .map(|x| x.1)
}

fn target(name: &str) -> Option<Target> {
    if name.trim() == "game" {
        return Some(Target::Game);
    }
    Target::ALL
        .into_iter()
        .find(|t| t.bonus().is_some_and(|b| Some(b) == bonus(name)))
}

/// One action as written; `round` and `play` are handled by the builder.
pub fn action(text: &str) -> Option<Action> {
    let text = text.trim();
    let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
    Some(match word {
        "pass" => Action::Pass,
        "done" => Action::Done,
        // Spec 037: the declarer's raise to barvni valat.
        "raise" => Action::BarvniValat,
        "bid" => Action::Bid(contract(rest)?),
        "king" => Action::CallKing(suit(rest)?),
        "packet" => Action::TakePacket(Packet::new(rest.trim().parse().ok()?)?),
        "discard" => Action::Discard(card(rest)?),
        "announce" => Action::Announce(bonus(rest)?),
        "kontra" => Action::Kontra(target(rest)?),
        "play" => Action::Play(card(rest.split_once(':').map_or(rest, |x| x.1))?),
        _ => return None,
    })
}

fn list(text: &str) -> Vec<String> {
    text.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Reads the hands of a file. Lines starting with `#` (but not `##`) are
/// comments.
pub fn parse(text: &str) -> Result<Vec<Spec>, String> {
    let mut out: Vec<Spec> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if let Some(head) = line.strip_prefix("## ") {
            let (id, title) = head.split_once(' ').unwrap_or((head, ""));
            out.push(Spec {
                id: id.to_string(),
                title: title.trim().to_string(),
                ..Spec::default()
            });
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(spec) = out.last_mut() else {
            return Err(format!("line {}: text before the first hand", n + 1));
        };
        let Some((key, value)) = line.split_once(':') else {
            return Err(format!("line {}: no key", n + 1));
        };
        let value = value.trim();
        let bad = |what: &str| format!("line {}: {what}", n + 1);
        match key.trim() {
            "kind" => spec.kind = value.to_string(),
            "source" => spec.source = value.to_string(),
            "dealer" => spec.dealer = Some(value.parse().map_err(|_| bad("dealer"))?),
            "seat" => spec.seat = Some(value.parse().map_err(|_| bad("seat"))?),
            "talon" => spec.talon = list(value),
            "actions" => spec.actions.extend(list(value)),
            "best" => spec.best = value.to_string(),
            "rules" => spec.extra_contracts = value == "extra contracts",
            k if k.starts_with("hand ") => {
                let s: usize = k[5..].trim().parse().map_err(|_| bad("hand seat"))?;
                if s > 3 {
                    return Err(bad("hand seat"));
                }
                spec.hands[s].extend(list(value));
            }
            other => return Err(bad(&format!("unknown key {other}"))),
        }
    }
    Ok(out)
}

/// Builds the game of a hand (see the module text).
pub fn build(spec: &Spec) -> Result<TestHand, String> {
    let err = |what: String| format!("{}: {what}", spec.id);
    let kind = kind_of(&spec.kind).ok_or_else(|| err(format!("kind {:?}", spec.kind)))?;
    if spec.source.len() < 20 {
        return Err(err("a source or reason is missing".into()));
    }
    let dealer = Seat::ALL[spec.dealer.ok_or_else(|| err("no dealer".into()))? % 4];
    let seat = Seat::ALL[spec.seat.ok_or_else(|| err("no seat".into()))? % 4];
    let best = action(&spec.best).ok_or_else(|| err(format!("best {:?}", spec.best)))?;
    let rules = if spec.extra_contracts {
        Rules {
            extra_contracts: true,
            ..Rules::DEFAULT
        }
    } else {
        Rules::DEFAULT
    };
    // The cards each seat must hold, the talon by position.
    let mut fixed = [CardSet::EMPTY; 4];
    let mut used = CardSet::EMPTY;
    let put = |set: &mut CardSet, c: Card, used: &mut CardSet| -> Result<(), String> {
        if used.contains(c) && !set.contains(c) {
            return Err(err(format!("{c} twice")));
        }
        set.insert(c);
        used.insert(c);
        Ok(())
    };
    for (hand, names) in fixed.iter_mut().zip(&spec.hands) {
        for name in names {
            let c = card(name).ok_or_else(|| err(format!("card {name:?}")))?;
            put(hand, c, &mut used)?;
        }
    }
    // The acting seat's hand is written whole: what it sees must not come
    // from the random fill. Counted as distinct cards.
    if fixed[seat.index()].len() != 12 {
        return Err(err(format!(
            "the acting seat lists {} cards, not its twelve",
            fixed[seat.index()].len()
        )));
    }
    let mut talon: [Option<Card>; 6] = [None; 6];
    if !spec.talon.is_empty() && spec.talon.len() != 6 {
        return Err(err("the talon needs six places".into()));
    }
    for (i, name) in spec.talon.iter().enumerate() {
        if name != "?" {
            let c = card(name).ok_or_else(|| err(format!("card {name:?}")))?;
            if used.contains(c) {
                return Err(err(format!("{c} twice")));
            }
            used.insert(c);
            talon[i] = Some(c);
        }
    }
    // Played cards go to their seats; a discard must be in the declarer's
    // hand line (or the taken packet).
    for a in &spec.actions {
        if let Some(rest) = a.strip_prefix("play ") {
            let (who, name) = rest
                .split_once(':')
                .ok_or_else(|| err(format!("{a:?}: play <seat>: <card>")))?;
            let s: usize = who.trim().parse().map_err(|_| err(format!("{a:?}")))?;
            let c = card(name).ok_or_else(|| err(format!("card {name:?}")))?;
            put(&mut fixed[s % 4], c, &mut used)?;
        } else if a != "round" && action(a).is_none() {
            return Err(err(format!("action {a:?}")));
        }
    }
    let free: Vec<Card> = (CardSet::FULL - used).iter().collect();
    let seed = spec
        .id
        .bytes()
        .fold(0x7E57_0000_0000_0033u64, |h, b| mix(h ^ u64::from(b)));
    let mut last = String::new();
    for attempt in 0..50_000u64 {
        let mut pool = free.clone();
        let mut state = mix(seed ^ attempt);
        for i in (1..pool.len()).rev() {
            state = mix(state);
            pool.swap(i, (state % (i as u64 + 1)) as usize);
        }
        let mut hands = fixed;
        let mut t = talon;
        let mut it = pool.into_iter();
        let mut ok = true;
        for slot in t.iter_mut().filter(|s| s.is_none()) {
            *slot = it.next();
        }
        for h in hands.iter_mut() {
            while h.len() < 12 {
                match it.next() {
                    Some(c) => {
                        h.insert(c);
                    }
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if !ok || hands.iter().any(|h| h.len() != 12) {
            return Err(err("more than twelve cards in a hand".into()));
        }
        let talon_cards = t.map(|c| c.expect("filled"));
        let Ok(deal) = Deal::new(hands, talon_cards) else {
            return Err(err("not a deal".into()));
        };
        match replay(&deal, dealer, rules, &spec.actions) {
            Ok(game) => {
                if game.to_act() != Some(seat) {
                    return Err(err(format!(
                        "seat {} to act, not {}",
                        game.to_act().map_or(9, |s| s.index()),
                        seat.index()
                    )));
                }
                if Kind::of(game.phase()) != Some(kind) {
                    return Err(err(format!(
                        "phase {:?} for kind {}",
                        game.phase(),
                        kind.name()
                    )));
                }
                if !game.legal_actions().contains(best) {
                    return Err(err(format!("{best:?} is not legal")));
                }
                if game.legal_actions().len() < 2 {
                    return Err(err("only one legal action".into()));
                }
                return Ok(TestHand {
                    id: spec.id.clone(),
                    title: spec.title.clone(),
                    kind,
                    source: spec.source.clone(),
                    game,
                    seat,
                    best,
                });
            }
            Err(e) => last = e,
        }
    }
    Err(err(format!("no deal replays the actions: {last}")))
}

/// Replays the actions on a deal.
fn replay(deal: &Deal, dealer: Seat, rules: Rules, actions: &[String]) -> Result<Game, String> {
    let mut game = Game::with_rules(deal, dealer, [0; 4], rules);
    for a in actions {
        if a == "round" {
            let mut n = 0;
            while game.phase() == Phase::Announcements {
                game.apply(Action::Done)
                    .map_err(|e| format!("round: {e:?}"))?;
                n += 1;
                if n > 8 {
                    return Err("round: no end".into());
                }
            }
            continue;
        }
        if let Some(rest) = a.strip_prefix("play ") {
            let who: usize = rest
                .split_once(':')
                .map_or(9, |x| x.0.trim().parse().unwrap_or(9));
            if game.to_act().map(|s| s.index()) != Some(who) {
                return Err(format!("{a}: seat {:?} is to play", game.to_act()));
            }
        }
        let action = action(a).ok_or_else(|| format!("action {a:?}"))?;
        let (phase, to_act, legal) = (game.phase(), game.to_act(), game.legal_actions());
        game.apply(action).map_err(|e| {
            format!(
                "{a}: {e:?} in {phase:?}, seat {:?} to act, legal {:?}",
                to_act.map(|s| s.index()),
                legal.iter().collect::<Vec<_>>()
            )
        })?;
    }
    Ok(game)
}

/// Reads and builds every hand of a file.
pub fn load(text: &str) -> Result<Vec<TestHand>, String> {
    parse(text)?.iter().map(build).collect()
}

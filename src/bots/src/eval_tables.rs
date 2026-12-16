//! E3 of spec 033 (criterion 7): per contract, how often it is played, the
//! declarer's win rate and mean points; per bonus and side, the claim rate
//! and success rate; per kontra level, the rate and success. Counted from
//! finished games; `src/bin/contract_table.rs` plays them.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use tarok_engine::rules::PagatUltimoWriter;
use tarok_engine::{Bonus, Game, Seat, Target};

/// The side of a claim or a kontra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The declarer and the true partner.
    Declarer = 0,
    Opponents = 1,
}

/// One contract.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContractRow {
    pub deals: u64,
    /// Not counted in klop.
    pub declarer_wins: u64,
    /// The declarer's entries, summed. 0 in klop.
    pub declarer_points: i64,
}

/// One bonus for one side.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClaimRow {
    pub claims: u64,
    pub made: u64,
    pub failed: u64,
}

/// One kontra level on one target.
#[derive(Clone, Copy, Debug, Default)]
pub struct KontraRow {
    /// Deals in which the target reached this level.
    pub count: u64,
    /// Of those, the deals the side that said this level won the target.
    pub won: u64,
}

/// The kontra target of a bonus.
pub const fn bonus_target(bonus: Bonus) -> Target {
    match bonus {
        Bonus::Trula => Target::Trula,
        Bonus::Kralji => Target::Kralji,
        Bonus::KraljUltimo => Target::KraljUltimo,
        Bonus::PagatUltimo => Target::PagatUltimo,
        Bonus::Valat => Target::Valat,
    }
}

const LEVELS: [&str; 4] = ["kontra", "re", "sub", "mort"];

#[derive(Clone, Debug, Default)]
pub struct Table {
    pub deals: u64,
    /// Deals of tri, dve, ena and their solo forms: the deals with claims.
    pub normal_deals: u64,
    /// By the contract's name.
    pub contracts: BTreeMap<String, ContractRow>,
    /// By bonus (in the order of [`Bonus::ALL`]) and [`Side`].
    pub claims: [[ClaimRow; 2]; 5],
    /// By target (in the order of [`Target::ALL`]) and level 1 to 4.
    pub kontras: [[KontraRow; 4]; 6],
}

fn side(game: &Game, seat: Seat) -> Side {
    if game.full().on_declarer_side(seat) {
        Side::Declarer
    } else {
        Side::Opponents
    }
}

impl Table {
    /// Adds one finished game.
    pub fn add(&mut self, game: &Game) {
        let public = game.public();
        let score = game.score().expect("a finished game");
        let contract = public.contract().expect("a contract");
        self.deals += 1;
        let row = self.contracts.entry(contract.to_string()).or_default();
        row.deals += 1;
        self.normal_deals += u64::from(contract.is_normal());
        let Some(declarer) = public.declarer() else {
            return; // klop: no declarer, no claims, no kontras.
        };
        row.declarer_wins += u64::from(score.declarer_won());
        row.declarer_points += i64::from(score.entry(declarer));
        let parts = score.parts(declarer);
        // The winner of each target, as a side.
        let mut winner = [None; 6];
        winner[0] = Some(if score.declarer_won() {
            Side::Declarer
        } else {
            Side::Opponents
        });
        let mut claimer = [Some(Side::Declarer), None, None, None, None, None];
        for (b, bonus) in Bonus::ALL.into_iter().enumerate() {
            let Some(seat) = public.announced(bonus) else {
                continue;
            };
            let s = side(game, seat);
            let part = match bonus {
                Bonus::Trula => parts.trula,
                Bonus::Kralji => parts.kralji,
                Bonus::KraljUltimo => parts.kralj_ultimo,
                Bonus::PagatUltimo => parts.pagat_ultimo,
                Bonus::Valat => parts.valat,
            };
            // The declarer writes plus when its side gains: a made claim of
            // its side, a failed claim of the opponents. 0: not scored (a
            // valat wipes the bonuses).
            // Under S41 b the announcer writes pagat ultimo itself.
            let own = bonus == Bonus::PagatUltimo
                && public.rules().pagat_writer == PagatUltimoWriter::Player;
            let gain = if own {
                score.parts(seat).pagat_ultimo.signum()
            } else {
                part.signum() * if s == Side::Declarer { 1 } else { -1 }
            };
            let row = &mut self.claims[b][s as usize];
            row.claims += 1;
            row.made += u64::from(gain > 0);
            row.failed += u64::from(gain < 0);
            let t = bonus_target(bonus) as usize;
            claimer[t] = Some(s);
            winner[t] = match gain {
                1 => Some(s),
                -1 => Some(other(s)),
                _ => None,
            };
        }
        for (t, target) in Target::ALL.into_iter().enumerate() {
            let level = public.kontra_level(target) as usize;
            let Some(owner) = claimer[t] else { continue };
            // A bonus a valat wiped out has no winner; it is left out here
            // as its claim is left out of the success rate.
            if winner[t].is_none() {
                continue;
            }
            for l in 1..=level {
                // Odd levels are said against the claim, even ones for it.
                let raiser = if l % 2 == 1 { other(owner) } else { owner };
                let row = &mut self.kontras[t][l - 1];
                row.count += 1;
                row.won += u64::from(winner[t] == Some(raiser));
            }
        }
    }

    pub fn to_json(&self, bot: &str, seed: u64) -> Value {
        let n = self.deals.max(1) as f64;
        let normal = self.normal_deals.max(1) as f64;
        let ratio = |a: u64, b: u64| {
            if b == 0 {
                Value::Null
            } else {
                json!(a as f64 / b as f64)
            }
        };
        let contracts: Vec<Value> = self
            .contracts
            .iter()
            .map(|(name, r)| {
                let klop = name == "klop";
                json!({
                    "contract": name,
                    "deals": r.deals,
                    "share": r.deals as f64 / n,
                    "declarer_win_rate": if klop { Value::Null } else { ratio(r.declarer_wins, r.deals) },
                    "declarer_mean_points": if klop || r.deals == 0 { Value::Null }
                        else { json!(r.declarer_points as f64 / r.deals as f64) },
                })
            })
            .collect();
        let mut claims = Vec::new();
        for (b, bonus) in Bonus::ALL.into_iter().enumerate() {
            for s in [Side::Declarer, Side::Opponents] {
                let r = self.claims[b][s as usize];
                claims.push(json!({
                    "bonus": format!("{bonus:?}"),
                    "side": if s == Side::Declarer { "declarer's side" } else { "opponents" },
                    "claims": r.claims,
                    "rate_per_deal": r.claims as f64 / n,
                    "rate_per_normal_deal": r.claims as f64 / normal,
                    "made": r.made,
                    "failed": r.failed,
                    "success_rate": ratio(r.made, r.made + r.failed),
                }));
            }
        }
        let mut kontras = Vec::new();
        for (t, target) in Target::ALL.into_iter().enumerate() {
            for (l, level) in LEVELS.iter().enumerate() {
                let r = self.kontras[t][l];
                kontras.push(json!({
                    "target": format!("{target:?}"),
                    "level": level,
                    "count": r.count,
                    "rate_per_deal": r.count as f64 / n,
                    "won": r.won,
                    "success_rate": ratio(r.won, r.count),
                }));
            }
        }
        json!({
            "bot": bot,
            "seed": seed,
            "deals": self.deals,
            "normal_deals": self.normal_deals,
            "engine_version": tarok_engine::VERSION,
            "contracts": contracts,
            "claims": claims,
            "kontras": kontras,
        })
    }
}

const fn other(s: Side) -> Side {
    match s {
        Side::Declarer => Side::Opponents,
        Side::Opponents => Side::Declarer,
    }
}

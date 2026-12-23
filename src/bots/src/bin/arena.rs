//! The arena from the command line (spec 011). From `src\bots`:
//!
//! ```text
//! cargo run --release --bin arena -- --a rule-v0 --b random --deals 1000 --seed 1101 --out results\rule-v0-vs-random-1101
//! ```
//!
//! Bots: `random`, `silent-random`, `rule-v0`, and `net` with
//! `--model PATH` (a weight file of spec 020; spec 022). `--b-model PATH`
//! gives B its own weight file, for a network against another (spec 032,
//! criterion 18); without it both nets use `--model`. Options:
//! `--threads N` (default: all cores), `--overwrite`, and for a net bot
//! `--a-choice RULE` / `--b-choice RULE` (spec 032; default `draw`):
//! draw, likely-before-play, likely-everywhere, drop-under-10, or
//! tempered:T (most likely before the first card, temperature T in card
//! play; T from 0 to 10 with at most two decimals; spec 032 part 1b), or
//! search (spec 040), or likely:512:0.5 (the app's strongest step, spec
//! 044, D384). `--home-suits`: the nets read the called suit as pik, as in
//! the app (spec 040, part 2); `--b-plain-suits` leaves B's net without it,
//! to measure it.
//! `--rules PRESET|SPEC` plays every game under a preset (`default`,
//! `pagat`, `majority`, `taroknet`) or the text form `S14=b,S25=b,...`;
//! the default is the Default (spec 036, criterion 19). The summary names
//! the rules.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use tarok_bots::arena::{self, Maker, maker, rules_arg};
use tarok_bots::net::ChoiceRule;
use tarok_bots::{Model, NetMaker};
use tarok_engine::Rules;

const USAGE: &str = "usage: arena --a BOT --b BOT --deals N --seed S --out PATH [--model PATH] [--b-model PATH] [--a-choice RULE] [--b-choice RULE] [--home-suits [--b-plain-suits]] [--threads N] [--rules PRESET|SPEC] [--overwrite]\n\
bots: random, silent-random, rule-v0, net (needs --model; --b-model gives B its own)\n\
rules of a net bot: draw (default), likely-before-play, likely-everywhere, drop-under-10, tempered:T (T from 0 to 10, at most two decimals), search, likely:POOL:POWER";

struct Args {
    a: String,
    b: String,
    deals: u64,
    seed: u64,
    out: PathBuf,
    model: Option<PathBuf>,
    b_model: Option<PathBuf>,
    a_choice: ChoiceRule,
    b_choice: ChoiceRule,
    /// The nets read the called suit as pik.
    home_suits: bool,
    /// B's net does not, all the same.
    b_plain_suits: bool,
    threads: usize,
    overwrite: bool,
    rules: Rules,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut a = None;
    let mut b = None;
    let mut deals = None;
    let mut seed = None;
    let mut out = None;
    let mut model = None;
    let mut b_model = None;
    let mut a_choice = ChoiceRule::Draw;
    let mut b_choice = ChoiceRule::Draw;
    let mut threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut home_suits = false;
    let mut b_plain_suits = false;
    let mut overwrite = false;
    let mut rules = Rules::DEFAULT;
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--a" => a = Some(value()?),
            "--b" => b = Some(value()?),
            "--deals" => deals = Some(value()?.parse().map_err(|e| format!("--deals: {e}"))?),
            "--seed" => seed = Some(value()?.parse().map_err(|e| format!("--seed: {e}"))?),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--model" => model = Some(PathBuf::from(value()?)),
            "--b-model" => b_model = Some(PathBuf::from(value()?)),
            "--a-choice" => a_choice = rule(&value()?)?,
            "--b-choice" => b_choice = rule(&value()?)?,
            "--threads" => threads = value()?.parse().map_err(|e| format!("--threads: {e}"))?,
            "--home-suits" => home_suits = true,
            "--b-plain-suits" => b_plain_suits = true,
            "--overwrite" => overwrite = true,
            "--rules" => rules = rules_arg(&value()?).map_err(|e| format!("--rules: {e}"))?,
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(Args {
        a: a.ok_or("--a is missing")?,
        b: b.ok_or("--b is missing")?,
        deals: deals.ok_or("--deals is missing")?,
        seed: seed.ok_or("--seed is missing")?,
        out: out.ok_or("--out is missing")?,
        model,
        b_model,
        a_choice,
        b_choice,
        home_suits,
        b_plain_suits,
        threads,
        overwrite,
        rules,
    })
}

fn rule(name: &str) -> Result<ChoiceRule, String> {
    ChoiceRule::from_name(name).ok_or(format!("unknown choice rule {name}"))
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    for (bot, rule, flag) in [
        (&args.a, args.a_choice, "--a-choice"),
        (&args.b, args.b_choice, "--b-choice"),
    ] {
        if bot != "net" && rule != ChoiceRule::Draw {
            eprintln!("{flag} is for a net bot, not {bot}\n{USAGE}");
            return ExitCode::from(2);
        }
    }
    if args.b_model.is_some() && args.b != "net" {
        eprintln!("--b-model is for a net bot as B, not {}\n{USAGE}", args.b);
        return ExitCode::from(2);
    }
    let load = |path: &PathBuf, home_suits: bool| -> Result<(Arc<Model>, String), String> {
        std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| Model::from_bytes(&bytes).map_err(|e| e.to_string()))
            .map(|model| match home_suits {
                // As the app plays it (spec 040, part 2).
                true => (
                    Arc::new(model.with_home_suits()),
                    format!("net:{}:home-suits", path.display()),
                ),
                false => (Arc::new(model), format!("net:{}", path.display())),
            })
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    // A's net comes from --model; B's from --b-model, else from --model.
    let a_net = args.a == "net";
    let b_net_from_model = args.b == "net" && args.b_model.is_none();
    let net = match (&args.model, a_net || b_net_from_model) {
        (None, true) => {
            eprintln!("net needs --model\n{USAGE}");
            return ExitCode::from(2);
        }
        (Some(path), true) => match load(path, args.home_suits) {
            Ok(net) => Some(net),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
        (_, false) => None,
    };
    let b_home = args.home_suits && !args.b_plain_suits;
    let b_path = match &args.b_model {
        None if args.b == "net" && args.b_plain_suits => args.model.as_ref(),
        own => own.as_ref(),
    };
    let b_net = match b_path {
        Some(path) => match load(path, b_home) {
            Ok(net) => Some(net),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
        None => net.clone(),
    };
    let pick = |name: &str,
                rule: ChoiceRule,
                net: &Option<(Arc<Model>, String)>|
     -> Option<Box<dyn Maker>> {
        if name == "net" {
            net.clone().map(|(model, path)| {
                // The rule is part of the name, except the default `draw`,
                // so the files of earlier matches keep their names.
                let name = match rule {
                    ChoiceRule::Draw => path,
                    other => format!("{path}:{}", other.name()),
                };
                Box::new(NetMaker { model, name, rule }) as Box<dyn Maker>
            })
        } else {
            maker(name).map(|k| Box::new(k) as Box<dyn Maker>)
        }
    };
    let (Some(a), Some(b)) = (
        pick(&args.a, args.a_choice, &net),
        pick(&args.b, args.b_choice, &b_net),
    ) else {
        eprintln!("unknown bot\n{USAGE}");
        return ExitCode::from(2);
    };
    let summary = PathBuf::from(format!("{}.json", args.out.display()));
    if summary.exists() && !args.overwrite {
        eprintln!("{} exists; pass --overwrite", summary.display());
        return ExitCode::from(1);
    }
    let t = match arena::run_under(
        a.as_ref(),
        b.as_ref(),
        args.seed,
        args.deals,
        args.threads,
        args.rules,
    ) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let written = match t.write(&args.out, args.overwrite) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let st = t.statistics();
    println!(
        "{} (A) against {} (B), {} deals x 8 seatings, seed {}, {} threads, {:.3} s",
        t.a,
        t.b,
        t.deals.len(),
        t.seed,
        t.threads,
        t.seconds
    );
    println!("  rules: {} ({})", t.rules.preset_name(), t.rules);
    for (name, i) in [("a", st.a), ("b", st.b), ("h", st.h), ("s", st.s)] {
        println!("  {name}: {:+.4} ({:+.4} to {:+.4})", i.mean, i.low, i.high);
    }
    println!(
        "  correlation of a and b {:+.3}; t {:+.2}; {}",
        st.correlation, st.t, st.words
    );
    println!(
        "  records: {} exported, {} replay to the same entries",
        written.records_exported, written.records_replayed_equal
    );
    println!(
        "  files: {}.json, {}-deals.json",
        args.out.display(),
        args.out.display()
    );
    ExitCode::SUCCESS
}

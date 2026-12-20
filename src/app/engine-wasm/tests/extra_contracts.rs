//! Spec 037 part 2, criterion 12: the WASM session plays odprti berač and
//! barvni valat under rules with the switch on, the bot levels choose
//! legal actions in them, the snapshot restores them and the review
//! replays them. Written from the criteria before the app code.

use std::sync::Arc;

use tarok_bots::Model;
use tarok_engine::{Action, Contract, Rules};
use tarok_wasm::parity::Picker;
use tarok_wasm::view::UserView;
use tarok_wasm::{Level, LoadedModel, Session, Snapshot, USER, review};

const ODPRTI: u8 = Contract::OdprtiBerac as u8;
const BARVNI: u8 = Contract::BarvniValat as u8;

fn switch_on() -> Rules {
    Rules::preset("pagat").unwrap()
}

/// The user goes for `first` (odprti berač, or solo tri and the raise);
/// everything else is the picker's.
fn choose(s: &Session, first: Contract, pick: &mut Picker) -> u16 {
    let legal = s.table().legal();
    let bid = Action::Bid(first).slot() as u16;
    let raise = Action::BarvniValat.slot() as u16;
    if legal.contains(&raise) {
        return raise;
    }
    if legal.contains(&bid) {
        return bid;
    }
    legal[pick.index(legal.len())]
}

/// Plays one deal and returns the user's view after every action.
fn play(s: &mut Session, first: Contract, pick: &mut Picker) -> Vec<UserView> {
    let mut views = vec![s.table().view()];
    while !s.table().is_over() {
        if s.table().to_act() == Some(USER) {
            let slot = choose(s, first, pick);
            s.apply_user(slot).unwrap();
        } else {
            s.bot_step().unwrap();
        }
        views.push(s.table().view());
    }
    views
}

fn check(level: Level, model: Option<LoadedModel>, deals: u64) -> [u32; 2] {
    let mut seen = [0u32; 2];
    for (k, first) in [Contract::OdprtiBerac, Contract::SoloTri]
        .into_iter()
        .enumerate()
    {
        for seed in 37_120..37_120 + deals {
            let mut s = Session::new_under(seed, level, model.clone(), 0, switch_on()).unwrap();
            let mut pick = Picker::new(seed);
            let views = play(&mut s, first, &mut pick);
            let last = views.last().unwrap();
            let contract = last.contract;
            if contract != Some([ODPRTI, BARVNI][k]) {
                continue;
            }
            seen[k] += 1;
            // The open hand: after trick 1 and to the end, the declarer's
            // cards, at every seat's view; never before.
            for v in &views {
                let open = v.contract == Some(ODPRTI)
                    && !v.tricks.is_empty()
                    && !(v.phase == "over" && v.tricks.len() == 1);
                assert_eq!(v.shown_hand.is_some(), open, "seed {seed}");
                if let (Some(shown), Some(0)) = (&v.shown_hand, v.declarer) {
                    assert_eq!(shown, &v.hand, "seed {seed}");
                }
            }
            // The raise changes the contract; the event names the seat.
            if contract == Some(BARVNI) {
                assert_eq!(
                    last.events
                        .iter()
                        .filter(|e| e.kind == "barvniValat")
                        .count(),
                    1
                );
            }
            let result = s.table().result().unwrap();
            let value = if k == 0 { 90 } else { 125 };
            let d = usize::from(result.declarer.unwrap());
            let factor = 1 << result.kontra[0];
            assert_eq!(result.parts[d][0].abs(), value * factor, "seed {seed}");
            assert_eq!(result.partner, None);
            // The review replays the deal under its record's rules.
            let r = review(&result.record).unwrap();
            assert_eq!(r.result, result);
            assert_eq!(r.events, last.events);
            assert_eq!(r.tricks, last.tricks);
            // Barvni valat keeps the packet of the contract it was raised from.
            assert_eq!(r.packet_size.is_some(), k == 1);
            assert_eq!(r.discards.len(), usize::from(r.packet_size.unwrap_or(0)));
            // A restore replays the bots' actions: they choose the same.
            let snap = Snapshot::from_json(&s.snapshot().to_json()).unwrap();
            let back = match &model {
                Some(m) => Session::restore_with(&snap, Some(m)).unwrap(),
                None => Session::restore(&snap).unwrap(),
            };
            assert_eq!(back.table().view(), *last);
        }
    }
    seen
}

#[test]
fn c12_both_contracts_at_the_levels_random_and_rules() {
    // Random bots bid over the user nearly always: more deals, fewer raises.
    for (level, deals, least) in [(Level::Random, 2_000, 5), (Level::Rules, 120, 20)] {
        let seen = check(level, None, deals);
        assert!(seen.iter().all(|&n| n >= least), "{level:?}: {seen:?}");
    }
}

#[test]
fn c12_both_contracts_at_the_level_net() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../models/tarok-c5/model.safetensors");
    let model = LoadedModel {
        model: Arc::new(
            Model::from_bytes(&std::fs::read(path).unwrap())
                .unwrap()
                .with_home_suits(),
        ),
        name: "tarok-c5".into(),
        sha256: "test".into(),
    };
    let seen = check(Level::Net, Some(model), 12);
    assert!(seen.iter().all(|&n| n >= 3), "{seen:?}");
}

/// With the switch off neither slot is ever offered.
#[test]
fn c12_the_default_offers_neither() {
    let mut s = Session::new(37_130, Level::Random);
    let mut pick = Picker::new(37_130);
    let slots = [
        Action::Bid(Contract::OdprtiBerac).slot() as u16,
        Action::BarvniValat.slot() as u16,
    ];
    for _ in 0..40 {
        while !s.table().is_over() {
            assert!(s.table().legal().iter().all(|l| !slots.contains(l)));
            if s.table().to_act() == Some(USER) {
                let legal = s.table().legal();
                s.apply_user(legal[pick.index(legal.len())]).unwrap();
            } else {
                s.bot_step().unwrap();
            }
        }
        s.next_deal().unwrap();
    }
}

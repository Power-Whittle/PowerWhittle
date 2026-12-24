//! Auto clearing: the pocket picks its own pattern, pass depth and bite, and says so.

use super::*;
use powerwhittle_core::entry::ClearingSettings;

fn auto(depth: f64) -> Params {
    Params {
        clearing: ClearingMode::Auto,
        depth,
        ..Params::default()
    }
}

/// The depths, deepest last, that `tp` cuts at.
fn levels(tp: &Toolpath) -> Vec<f64> {
    let mut zs: Vec<f64> = tp
        .moves
        .iter()
        .filter(|m| m.kind == MoveKind::Cut)
        .map(|m| (m.to.z * 1000.0).round() / 1000.0)
        .collect();
    zs.sort_by(|a, b| b.total_cmp(a));
    zs.dedup();
    zs
}

#[test]
fn a_new_pocket_starts_on_auto_and_an_old_one_stays_manual() {
    let doc = powerwhittle_core::testing::document_with(vec![square(0.0, 0.0, 20.0)]);
    assert_eq!(
        PocketToolpath::initial_params(&doc).clearing,
        ClearingMode::Auto
    );
    // saved before Auto existed: no clearing mode, so it cuts as it always did
    let mut old = serde_json::to_value(Params::default()).unwrap();
    old.as_object_mut().unwrap().remove("clearing");
    let old: Params = serde_json::from_value(old).unwrap();
    assert_eq!(old.clearing, ClearingMode::Manual);
}

#[test]
fn auto_clears_adaptively_one_bit_diameter_a_pass() {
    // a 6 mm bit set to 3 mm passes: Auto goes 6 mm a pass, a light bite at a time
    let tp = pocket(40.0, &auto(12.0)).unwrap();
    assert_eq!(levels(&tp), vec![-6.0, -12.0]);
    let mut manual = Params {
        strategy: Strategy::Adaptive,
        depth: 12.0,
        ..Params::default()
    };
    manual.tool.pass_depth = 6.0;
    assert_eq!(tp.moves, pocket(40.0, &manual).unwrap().moves);
}

#[test]
fn auto_ignores_the_manual_choices_left_on_it() {
    let leftover = Params {
        strategy: Strategy::Raster,
        motion: Motion::Trochoidal,
        ways: Ways::Both,
        ..auto(6.0)
    };
    assert_eq!(
        pocket(30.0, &leftover).unwrap().moves,
        pocket(30.0, &auto(6.0)).unwrap().moves
    );
}

#[test]
fn auto_passes_stay_within_the_flutes_and_follow_the_setting() {
    let mut short = auto(12.0);
    short.tool.flute_length = 4.0;
    let tp = pocket(40.0, &short).unwrap();
    let zs = levels(&tp);
    assert!(
        zs.windows(2).all(|w| w[0] - w[1] <= 4.0 + 1e-6) && zs[0] >= -4.0 - 1e-6,
        "{zs:?}"
    );
    // deeper passes when asked: twice the diameter, one 12 mm pass
    let deep = Params {
        auto_pass_depth: 200.0,
        ..auto(12.0)
    };
    assert_eq!(levels(&pocket(40.0, &deep).unwrap()), vec![-12.0]);
}

#[test]
fn auto_says_what_it_picked() {
    let choice = auto_choice(&auto(12.0), &ClearingSettings::default());
    // the light step, 10 % of a 6 mm bit
    assert!((choice.bite - 0.6).abs() < 1e-9, "{choice:?}");
    assert!((choice.pass_depth - 6.0).abs() < 1e-9, "{choice:?}");
    assert_eq!(choice.passes, 2);
}

#[test]
fn auto_feeds_go_by_its_thin_bite() {
    // the toolpath's bit carries the bite as its stepover, so its feeds are judged by the
    // thin chip the bite makes, not the bit's clearing stepover
    let tp = pocket(40.0, &auto(6.0)).unwrap();
    assert!(
        (tp.tool.stepover - 0.1).abs() < 1e-9,
        "{}",
        tp.tool.stepover
    );
    assert!((tp.tool.pass_depth - 6.0).abs() < 1e-9);
}

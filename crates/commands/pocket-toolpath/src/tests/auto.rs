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
fn auto_clears_adaptively_at_the_bits_own_pass_depth() {
    // the pass depth is the bit's, from the Bit Library: 3 mm a pass for the default bit
    let tp = pocket(40.0, &auto(12.0)).unwrap();
    assert_eq!(levels(&tp), vec![-3.0, -6.0, -9.0, -12.0]);
    let manual = Params {
        strategy: Strategy::Adaptive,
        depth: 12.0,
        ..Params::default()
    };
    assert_eq!(tp.moves, pocket(40.0, &manual).unwrap().moves);
    // a bit set to deeper passes cuts deeper ones
    let mut deeper = auto(12.0);
    deeper.tool.pass_depth = 6.0;
    assert_eq!(levels(&pocket(40.0, &deeper).unwrap()), vec![-6.0, -12.0]);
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
fn auto_says_what_it_picked() {
    let choice = auto_choice(&auto(12.0), &ClearingSettings::default());
    // the light step, 10 % of a 6 mm bit, and the bit's own 3 mm passes
    assert!((choice.bite - 0.6).abs() < 1e-9, "{choice:?}");
    assert!((choice.pass_depth - 3.0).abs() < 1e-9, "{choice:?}");
    assert_eq!(choice.passes, 4);
    // evened out: 10 mm at 3 mm a pass is four passes of 2.5 mm
    let choice = auto_choice(&auto(10.0), &ClearingSettings::default());
    assert!((choice.pass_depth - 2.5).abs() < 1e-9, "{choice:?}");
    assert_eq!(choice.passes, 4);
}

#[test]
fn auto_feeds_go_by_its_thin_bite() {
    // the toolpath's bit carries the bite as its stepover, so its feeds are judged by the
    // thin chip the bite makes, not the bit's clearing stepover; its pass depth is its own
    let tp = pocket(40.0, &auto(6.0)).unwrap();
    assert!(
        (tp.tool.stepover - 0.1).abs() < 1e-9,
        "{}",
        tp.tool.stepover
    );
    assert!((tp.tool.pass_depth - 3.0).abs() < 1e-9);
}

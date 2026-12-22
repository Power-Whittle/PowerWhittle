//! Rapid moves around a cut that goes on into the spoilboard (#1081).

use super::*;

/// #1081: a slot cut 6 mm past the 18 mm board's underside lifts straight up out of
/// itself at the end. The material below the underside is the spoilboard, which the
/// Spoilboard check speaks for: the retract out of the slot is no rapid crash.
#[test]
fn the_retract_out_of_a_cut_into_the_spoilboard_is_no_crash() {
    let path = slot("Slot", 50.0, 20.0, 180.0, 24.0);
    let found = check(&job(), &[&path], &Limits::default());
    assert!(!found.iter().any(|f| f.check == Check::Rapids), "{found:?}");
}

#[test]
fn a_rapid_through_the_material_under_a_cut_into_the_spoilboard_is_still_a_crash() {
    let mut path = slot("Slot", 50.0, 20.0, 180.0, 24.0);
    // from the bottom of the slot sideways through the board still there beside it
    path.moves
        .insert(3, mv(MoveKind::Rapid, 180.0, 120.0, -24.0));
    let found = check(&job(), &[&path], &Limits::default());
    assert!(found.iter().any(|f| f.check == Check::Rapids), "{found:?}");
}

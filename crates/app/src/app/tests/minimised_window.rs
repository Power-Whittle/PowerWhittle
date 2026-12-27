//! A minimized window keeps running with no room at all (Windows reports 0 x 0), and a window
//! dragged very short or narrow leaves a view a sliver: every view draws nothing there
//! instead of crashing (#938, #1134).

use super::*;

/// The sizes a window can be left at: minimized (Windows), dragged flat, dragged thin.
const NO_ROOM: [egui::Vec2; 3] = [vec2(0.0, 0.0), vec2(1280.0, 0.0), vec2(0.0, 800.0)];

/// The job from #1134: 600 x 400 x 20 mm with Smart Snapping on, so the snap grid is drawn.
fn job_from_the_report() -> Harness {
    let mut h = Harness::new();
    h.given_options(|o| o.snapping.smart_snapping = true);
    h.frame(vec![]);
    h
}

/// Shrinks the window to each of [`NO_ROOM`] for a few frames, then brings it back.
fn shrink_and_restore(h: &mut Harness) {
    let full = h.window;
    for size in NO_ROOM {
        h.window = size;
        for _ in 0..3 {
            h.frame(vec![]);
        }
    }
    h.window = full;
    h.frame(vec![]);
    h.frame(vec![]);
}

#[test]
fn minimising_with_the_2d_view_showing_does_not_crash() {
    let mut h = job_from_the_report();
    h.show_view(View::TwoD);
    shrink_and_restore(&mut h);
    assert!(!h.shapes.is_empty(), "the view draws again once restored");
}

#[test]
fn minimising_with_the_3d_view_showing_does_not_crash() {
    let mut h = job_from_the_report();
    h.show_view(View::ThreeD);
    shrink_and_restore(&mut h);
    assert!(!h.shapes.is_empty(), "the view draws again once restored");
}

#[test]
fn minimising_with_the_views_split_does_not_crash() {
    for split in ["split_side_by_side", "split_picture"] {
        let mut h = job_from_the_report();
        h.invoke(split);
        h.frame(vec![]);
        shrink_and_restore(&mut h);
        assert!(
            !h.shapes.is_empty(),
            "{split}: the views draw again once restored"
        );
    }
}

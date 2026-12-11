//! Every tutorial played in the app headless, beat by beat, as `--tutorial-capture` plays it,
//! without taking pictures: each beat must still find what its line is about, so a moved or
//! renamed button shows up here before a video points at nothing.

use super::*;
use crate::app::help_pictures::{Mark, where_is};
use crate::app::tutorials::{Beat, Capture, LAYOUT, TUTORIALS, pointer, start, tutorial};

/// The app ready for a tutorial, as `take_pictures` leaves it.
fn ready() -> Harness {
    let mut h = Harness::at_start();
    h.window = LAYOUT.into();
    h.app.options.general.layout = crate::options::WindowLayout::Ribbon;
    crate::marks::switch_on(&h.ctx);
    h.ctx.set_embed_viewports(true);
    h
}

/// Plays `beat`, the pointer left where it wants it.
fn play(h: &mut Harness, beat: &Beat) {
    start(beat, &mut h.app, &h.ctx);
    h.frame(vec![Event::PointerGone]);
    for _ in 0..4 {
        h.frame(vec![]);
    }
    if let Some(at) = pointer(beat, &h.ctx) {
        h.frame(vec![Event::PointerMoved(at)]);
    }
    for _ in 0..3 {
        h.frame(vec![]);
    }
}

/// The overview played up to and including beat `id`.
fn overview_at(id: &str) -> Harness {
    let mut h = ready();
    for beat in tutorial("overview").expect("the overview").beats {
        play(&mut h, beat);
        if beat.id == id {
            return h;
        }
    }
    panic!("no beat {id}");
}

#[test]
fn every_tutorial_beat_finds_its_target_and_its_pointers_place() {
    let mut lost = vec![];
    for tutorial in TUTORIALS {
        let mut h = ready();
        let window = Rect::from_min_size(Pos2::ZERO, h.window);
        for beat in tutorial.beats {
            play(&mut h, beat);
            let target = where_is(&h.app, &h.ctx, beat.mark);
            let seen = target.is_some_and(|r| window.contains_rect(r) && r.is_positive());
            if !matches!(beat.mark, Mark::None) && !seen {
                lost.push(format!("{}: {:?} at {target:?}", beat.id, beat.mark));
            }
            if beat.pointer.is_some() && pointer(beat, &h.ctx).is_none() {
                lost.push(format!("{}: where its pointer rests", beat.id));
            }
        }
    }
    assert!(
        lost.is_empty(),
        "these beats point at nothing (crates/app/src/tutorials/):\n{}",
        lost.join("\n")
    );
}

#[test]
fn the_overviews_status_bar_shows_where_the_pointer_is() {
    let h = overview_at("status-bar");
    let (figures, _) = h.coordinates().expect("the pointer is over the board");
    assert!(h.texts().contains(&figures), "{figures}");
}

#[test]
fn the_overviews_tooltip_says_what_the_button_does() {
    let tips = overview_at("tooltip").texts();
    assert!(
        tips.iter().any(|t| t.starts_with("Draw Circle: ")),
        "{tips:?}"
    );
}

#[test]
fn the_overviews_help_page_is_the_open_tools() {
    let h = overview_at("help-page");
    assert!(matches!(h.app.info, Some(Info::Help("draw_circle"))));
}

#[test]
fn the_overview_previews_and_saves_the_toolpaths_it_makes() {
    let h = overview_at("save");
    assert_eq!(h.app.doc.toolpaths.len(), 2);
    assert!(h.app.preview.material.is_some(), "cut into the material");
    assert!(h.app.available("save_toolpaths"), "ready to press");
}

#[test]
fn no_tutorial_beat_shows_the_coarse_preview_warning() {
    for tutorial in TUTORIALS {
        let mut h = ready();
        for beat in tutorial.beats {
            play(&mut h, beat);
            let warned: Vec<_> = (h.texts().into_iter())
                .filter(|t| t.contains("Coarse preview"))
                .collect();
            assert!(warned.is_empty(), "{}: {warned:?}", beat.id);
        }
    }
}

#[test]
fn a_capture_leaves_the_build_name_out_of_the_status_bar() {
    let name = powerwhittle_build_name::this_name();
    let mut h = ready();
    h.frame(vec![]);
    assert!(
        h.texts().contains(&name),
        "{name} is there for everyone else"
    );
    let overview = tutorial("overview").expect("the overview");
    h.app.tutorial = Some(Capture::new(&h.ctx, overview, std::path::PathBuf::new()));
    h.frame(vec![]);
    assert!(!h.texts().contains(&name), "{name}");
}

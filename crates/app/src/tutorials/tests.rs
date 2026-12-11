//! The timeline a tutorial's capture writes, and the tutorials' own lists.

use super::*;

fn beat(id: &'static str, mark: Mark) -> Beat {
    Beat {
        id,
        setup: |_, _| {},
        mark,
        pointer: None,
    }
}

fn rect(x: f32, y: f32, width: f32, height: f32) -> egui::Rect {
    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(width, height))
}

#[test]
fn the_timeline_says_where_each_target_is_in_its_frame() {
    let mut timeline = Timeline::new("overview");
    let window = [3840, 2160];
    timeline.add(&beat("whole-window", Mark::None), None, window, 2.0);
    let file = timeline.add(
        &beat("draw", Mark::At("tool:draw_circle")),
        Some(rect(10.0, 20.5, 30.0, 40.0)),
        window,
        2.0,
    );
    assert_eq!(file, "frames/02-draw.png");
    assert_eq!(
        serde_json::to_value(&timeline).unwrap(),
        serde_json::json!({
            "tutorial": "overview",
            "window": { "width": 3840, "height": 2160 },
            "pixels_per_point": 2.0,
            "beats": [
                {
                    "index": 1,
                    "id": "whole-window",
                    "frame": "frames/01-whole-window.png",
                    "target": null,
                    "rect": null
                },
                {
                    "index": 2,
                    "id": "draw",
                    "frame": "frames/02-draw.png",
                    "target": "tool:draw_circle",
                    "rect": { "x": 20, "y": 41, "width": 60, "height": 80 }
                }
            ]
        })
    );
    assert_eq!(timeline.lost(), Vec::<String>::new());
}

#[test]
fn a_target_partly_off_the_window_is_cut_to_it() {
    let window = [2560, 1440];
    let place = Place::of(rect(-10.0, 1070.0, 50.0, 40.0), 4.0 / 3.0, window);
    let in_sight = Place {
        x: 0,
        y: 1427,
        width: 53,
        height: 13,
    };
    assert_eq!(place, Some(in_sight));
    assert_eq!(Place::of(rect(2000.0, 0.0, 9.0, 9.0), 2.0, window), None);
}

#[test]
fn a_target_not_on_screen_is_named() {
    let mut timeline = Timeline::new("overview");
    let gone = beat("view-3d", Mark::At("view-cube"));
    timeline.add(&gone, None, [3840, 2160], 2.0);
    assert_eq!(timeline.lost(), ["view-3d: view-cube"]);
}

#[test]
fn the_timeline_is_written_where_its_frames_are() {
    let dir = std::env::temp_dir().join(format!("powerwhittle-timeline-{}", std::process::id()));
    let mut timeline = Timeline::new("overview");
    timeline.add(&beat("draw", Mark::None), None, [3840, 2160], 2.0);
    let path = timeline.write(&dir).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(path, dir.join("timeline.json"));
    let back: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(back["beats"][0]["id"], "draw");
}

#[test]
fn the_pointer_is_moved_once_to_where_a_beat_wants_it() {
    let ctx = egui::Context::default();
    let overview = tutorial("overview").unwrap();
    let mut capture = Capture::new(&ctx, overview, PathBuf::new());
    assert_eq!(capture.pointer_move(), None);
    let at = egui::pos2(100.0, 50.0);
    capture.to = Some(at);
    assert_eq!(
        capture.pointer_move(),
        Some(egui::Event::PointerMoved(at)),
        "moved there"
    );
    assert_eq!(capture.pointer_move(), None, "left still: a tooltip shows");
    capture.to = None;
    assert_eq!(capture.pointer_move(), Some(egui::Event::PointerGone));
}

#[test]
fn a_tutorial_is_found_by_its_id_or_the_ids_there_are_are_named() {
    assert_eq!(tutorial("overview").map(|t| t.id), Ok("overview"));
    let why = tutorial("no-such").map(|t| t.id).unwrap_err();
    assert!(why.contains("no-such") && why.contains("overview"), "{why}");
}

#[test]
fn every_beat_has_an_id_of_its_own_fit_for_a_file_name() {
    for tutorial in TUTORIALS {
        let mut seen = std::collections::BTreeSet::new();
        for beat in tutorial.beats {
            assert!(seen.insert(beat.id), "{}: {} twice", tutorial.id, beat.id);
            let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            assert!(beat.id.chars().all(plain), "{}", beat.id);
        }
        assert!(!seen.is_empty(), "{}: no beats", tutorial.id);
    }
}

#[test]
fn each_beat_starts_with_the_pointer_off_the_window() {
    let ctx = egui::Context::default();
    let mut capture = Capture::new(&ctx, tutorial("overview").unwrap(), PathBuf::new());
    // the desktop's own pointer may be over the window, which the capture never put there
    for _ in 0..2 {
        capture.let_go();
        assert_eq!(capture.pointer_move(), Some(egui::Event::PointerGone));
        assert_eq!(capture.pointer_move(), None, "once is enough");
    }
}

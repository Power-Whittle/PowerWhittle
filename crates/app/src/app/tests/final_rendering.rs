//! 3D view ▸ Final Rendering: opening it, what it draws (as carved or as designed), what is
//! in the way, and saving the picture. The pictures are made on the computer's graphics card
//! when there is one; with none, those tests pass without making one.

use super::*;
use crate::final_render::test_card;
use powerwhittle_final_render::source::{Note, Source};

/// A job with a pocket toolpath in a 40 mm square.
fn pocketed() -> Harness {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 50.0, 50.0);
    let params = h.opening_settings("pocket_toolpath");
    h.run("pocket_toolpath", &params).unwrap();
    h
}

/// Frames until `done` says so, or about a minute: a software card (Windows CI) is slow.
fn frames_until(h: &mut Harness, done: impl Fn(&Harness) -> bool) -> bool {
    for _ in 0..3000 {
        if done(h) {
            return true;
        }
        h.frame(vec![]);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    done(h)
}

#[test]
fn it_opens_from_the_3d_view_s_menu_and_button_framed_as_the_view() {
    let mut h = Harness::new();
    assert!(h.available("final_rendering"));
    assert!(
        h.view_3d_menu()
            .iter()
            .any(|item| item.action == "final_rendering"),
        "the 3D view's right-click menu has Final Rendering…"
    );
    h.app.orbit = view3d::Orbit::TOP;
    h.invoke("final_rendering");
    h.frame(vec![]);
    let fr = &h.app.final_rendering;
    assert!(fr.open);
    assert_eq!(fr.camera.map(|c| c.0), Some(view3d::Orbit::TOP));
}

#[test]
fn with_no_graphics_card_it_says_so_in_red() {
    let mut h = Harness::new();
    h.invoke("final_rendering");
    h.frame(vec![]);
    assert_eq!(
        h.app.final_rendering_refusal(),
        Some(tr!("final-rendering-no-card"))
    );
    assert!(!h.app.final_rendering.making(), "nothing is made");
}

#[test]
fn a_wrapped_rotary_view_is_refused_with_how_to_draw_it_flat() {
    let mut h = Harness::new();
    if let Some(card) = test_card() {
        h.app.final_rendering.set_card(card);
    }
    h.app.doc.job.rotary = Some(powerwhittle_core::document::Rotary {
        diameter: 50.0,
        along: powerwhittle_core::document::Along::default(),
        blank: powerwhittle_core::document::Blank::default(),
        support: powerwhittle_core::document::Support::default(),
    });
    h.app.display.auto_wrapping = true;
    let refused = h.app.final_rendering_refusal();
    if h.app.final_rendering.card.is_some() {
        assert_eq!(refused, Some(tr!("final-rendering-wrapped")));
    }
    h.app.display.auto_wrapping = false;
    if h.app.final_rendering.card.is_some() {
        assert_eq!(h.app.final_rendering_refusal(), None, "drawn flat");
    }
}

#[test]
fn as_carved_with_no_toolpaths_draws_the_model_as_designed_and_says_so() {
    let h = Harness::new();
    let plan = h.app.final_rendering_plan();
    assert_eq!(plan.source, Source::AsDesigned);
    assert_eq!(plan.note, Some(Note::NoToolpaths));
    assert!(!plan.preview_first);
}

#[test]
fn as_carved_runs_the_preview_first_when_the_toolpaths_changed_since() {
    let mut h = pocketed();
    let plan = h.app.final_rendering_plan();
    assert!(plan.preview_first, "no preview yet");
    h.preview_all(true);
    let plan = h.app.final_rendering_plan();
    assert_eq!(plan.source, Source::AsCarved);
    assert!(!plan.preview_first, "previewed since");
    // the pocket's moves changed (calculated again): the preview is out of date
    let id = *h.app.doc.toolpaths.keys().next().unwrap();
    let toolpath = h.app.doc.toolpaths.get_mut(&id).unwrap();
    toolpath.moves.pop();
    assert!(h.app.final_rendering_plan().preview_first);
    // As designed never needs the preview
    h.app.final_rendering.settings.source = Source::AsDesigned;
    assert!(!h.app.final_rendering_plan().preview_first);
}

#[test]
fn a_preview_of_only_some_toolpaths_is_out_of_date_for_as_carved() {
    let mut h = pocketed();
    let params = h.opening_settings("pocket_toolpath");
    h.run("pocket_toolpath", &params).unwrap();
    let first = *h.app.doc.toolpaths.keys().next().unwrap();
    h.app.preview_ids(&[first]);
    assert!(h.app.final_rendering_plan().preview_first);
    h.preview_all(true);
    assert!(!h.app.final_rendering_plan().preview_first);
}

/// On a card: opening the window brings the preview up to date, then shows a picture of the
/// carved job; Save PNG makes it at full size and saves it.
#[test]
fn the_picture_warms_up_in_the_window_and_saves_as_a_png() {
    let Some(card) = test_card() else {
        return;
    };
    let mut h = pocketed();
    h.app.final_rendering.set_card(card);
    // small, so the test is quick on a software card
    h.app.final_rendering.settings.size = powerwhittle_final_render::look::Size::Custom(96, 64);
    h.app.final_rendering.settings.quality = powerwhittle_final_render::warm_up::Quality::Draft;
    // and the grid and the window's picture small too: the coarsest preview, a small screen
    h.app.display.detail = 0;
    h.window = vec2(640.0, 400.0);
    h.invoke("final_rendering");
    assert!(
        frames_until(&mut h, |h| h.app.final_rendering.shown.is_some()),
        "a picture shows"
    );
    assert!(
        h.app.preview.material.is_some() && !h.app.final_rendering_plan().preview_first,
        "the preview was run first"
    );
    let path = std::env::temp_dir().join(format!("pw-final-rendering-{}.png", std::process::id()));
    let plan = h.app.final_rendering_plan();
    h.app.save_final_rendering_as(plan, path.clone());
    assert!(
        frames_until(&mut h, |h| h.app.final_rendering.saving.is_none()),
        "saved"
    );
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(&path).unwrap()));
    let reader = decoder.read_info().unwrap();
    let info = reader.info();
    assert_eq!((info.width, info.height), (96, 64));
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let _ = std::fs::remove_file(path);
}

/// Makes the help page's picture (`crates/help/pictures/final-rendering.png`) on this
/// computer's graphics card, offscreen: `cargo test -p powerwhittle --bin powerwhittle
/// write_final_rendering_picture -- --ignored`.
#[test]
#[ignore = "writes the help picture; run by hand on a computer with a graphics card"]
fn write_final_rendering_picture() {
    let card = test_card().expect("a graphics card");
    let mut h = Harness::new();
    h.app.doc.job.width = 260.0;
    h.app.doc.job.height = 110.0;
    h.app.doc.job.colour = cmd_materials::Material::Cherry.colour().unwrap();
    let mut text = h.default_settings("draw_text");
    text["text"] = "Whittle".into();
    text["height"] = 42.0.into();
    text["font"] = "DejaVu Serif".into();
    text["bold"] = true.into();
    text["anchor"] = serde_json::json!({ "x": 18.0, "y": 32.0 });
    h.run("draw_text", &text).unwrap();
    h.close_form();
    h.invoke("vcarve_engrave_toolpath");
    let carve = h.form_settings().clone();
    h.run("vcarve_engrave_toolpath", &carve).unwrap();
    h.close_form();
    h.app.final_rendering.set_card(card);
    h.app.final_rendering.settings.size = powerwhittle_final_render::look::Size::Custom(900, 500);
    h.app.final_rendering.settings.lighting =
        powerwhittle_final_render::look::Lighting::RakingLight;
    h.app.final_rendering.settings.sun = Some((215.0, 28.0));
    h.app.orbit = view3d::Orbit::default();
    h.app.framing.zoom = 1.35;
    h.invoke("final_rendering");
    assert!(frames_until(&mut h, |h| h
        .app
        .final_rendering
        .shown
        .is_some()));
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../help/pictures/final-rendering.png");
    let plan = h.app.final_rendering_plan();
    h.app.save_final_rendering_as(plan, path);
    assert!(frames_until(&mut h, |h| h
        .app
        .final_rendering
        .saving
        .is_none()));
}

fn click_text(h: &mut Harness, text: &str) {
    let at = h
        .text_at(text)
        .unwrap_or_else(|| panic!("{text} not shown"));
    h.frame(vec![Event::PointerMoved(at)]);
    h.press(at, true, Modifiers::NONE);
    h.press(at, false, Modifiers::NONE);
    h.frame(vec![]);
}

/// Closing the window while a picture is being saved asks first: Keep making it leaves it
/// open and saving; Stop and close throws the picture away and closes.
#[test]
fn closing_while_a_picture_is_saved_asks_first() {
    let mut h = pocketed();
    h.invoke("final_rendering");
    h.app.final_rendering.saving = Some((
        crate::final_render::Render::waiting(),
        std::env::temp_dir().join("never-saved.png"),
        (96, 64),
    ));
    // the window's own close, as its cross does
    h.app.final_rendering.closing = true;
    // a modal's first frame only sizes it
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.app.final_rendering.open, "still open while it asks");
    click_text(
        &mut h,
        &powerwhittle_i18n::tr!("final-rendering-keep-making"),
    );
    let fr = &h.app.final_rendering;
    assert!(fr.open && !fr.closing && fr.saving.is_some());
    h.app.final_rendering.closing = true;
    h.frame(vec![]);
    h.frame(vec![]);
    click_text(
        &mut h,
        &powerwhittle_i18n::tr!("final-rendering-close-anyway"),
    );
    let fr = &h.app.final_rendering;
    assert!(!fr.open && fr.saving.is_none(), "stopped and closed");
}

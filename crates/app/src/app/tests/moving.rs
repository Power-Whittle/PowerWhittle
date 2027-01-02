//! Moving, transforming, aligning, cutting, copying, pasting, deleting and undo.

use super::*;

/// Drives the real UI headlessly, one frame per call, with synthetic pointer input.
#[test]
fn cut_copy_and_paste_vectors() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 20.0, 10.0);
    let before = h.doc().vectors.len();
    assert!(before > 0);
    assert!(!h.available("paste"));
    h.invoke("copy");
    h.invoke("paste");
    assert_eq!(h.doc().vectors.len(), before + h.on_clipboard());
    assert_eq!(
        h.doc().selection.len(),
        h.on_clipboard(),
        "the pasted copies are selected"
    );
    h.invoke("cut");
    assert_eq!(
        h.doc().vectors.len(),
        before,
        "cut takes the selection away"
    );
    h.invoke("undo");
    assert_eq!(h.doc().vectors.len(), before + h.on_clipboard());
}

#[test]
fn dragging_with_the_rectangle_tool_draws_that_rectangle() {
    let mut h = Harness::new();
    h.invoke("draw_rectangle");
    h.frame(vec![]);
    let (from, to) = (h.at(100.0, 100.0), h.at(300.0, 200.0));
    h.drag(from, to);
    assert_eq!(h.doc().vectors.len(), 1);
    let b = h.doc().vectors.values().next().unwrap().bounds();
    assert!(
        near(b.min, Point::new(100.0, 100.0)) && near(b.max, Point::new(300.0, 200.0)),
        "{b:?}"
    );
    assert!(h.can_undo());
    let width = h.form_value("width").as_f64().unwrap();
    assert!(
        (width - 200.0).abs() < 2.0,
        "the form shows the dragged size, got {width}"
    );
}

#[test]
fn set_size_with_link_xy_works_out_the_other_box_from_the_one_typed() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 50.0, 20.0);
    h.invoke("set_size");
    h.frame(vec![]);
    h.set_form_value("/height", 40.0.into());
    h.frame(vec![]);
    let params = h.form_settings();
    assert_eq!(
        params["width"].as_f64(),
        Some(100.0),
        "the height sets the width"
    );
    h.set_form_value("/width", 25.0.into());
    h.frame(vec![]);
    let params = h.form_settings();
    assert_eq!(
        params["height"].as_f64(),
        Some(10.0),
        "the width sets the height"
    );
    h.set_form_value("/keep_proportions", false.into());
    h.set_form_value("/height", 33.0.into());
    h.frame(vec![]);
    let params = h.form_settings();
    assert_eq!(
        params["width"].as_f64(),
        Some(25.0),
        "unlinked, each stands alone"
    );
}

#[test]
fn set_size_items_one_by_one_with_link_xy_goes_by_the_box_typed() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 50.0, 20.0);
    h.rectangle(100.0, 10.0, 10.0, 40.0);
    let both: Vec<EntityId> = h.doc().vectors.keys().copied().collect();
    h.select(both);
    h.invoke("set_size");
    h.frame(vec![]);
    h.set_form_value("/mode", "scale_items_individually".into());
    h.set_form_value("/height", 30.0.into());
    h.frame(vec![]);
    let params = h.form_settings();
    assert_eq!(
        params["by_height"].as_bool(),
        Some(true),
        "sized by the height"
    );
    assert_eq!(params["height"].as_f64(), Some(30.0));
    h.set_form_value("/width", 12.0.into());
    h.frame(vec![]);
    let params = h.form_settings();
    assert_eq!(
        params["by_height"].as_bool(),
        Some(false),
        "now by the width"
    );
    assert_eq!(params["width"].as_f64(), Some(12.0));
}

#[test]
fn set_sizes_z_settings_follow_whether_components_are_selected() {
    let mut h = Harness::new();
    h.open_document(powerwhittle_core::testing::domed());
    h.invoke("set_size");
    h.frame(vec![]);
    let components = |h: &Harness| h.form_settings()["components"].as_bool();
    assert_eq!(components(&h), Some(false), "nothing selected yet");
    assert!(h.text_at("Auto Scale Z").is_none(), "no Z settings yet");
    h.given_document(|doc| doc.selected_components = [EntityId(1)].into());
    h.frame(vec![]);
    h.frame(vec![]);
    assert_eq!(
        components(&h),
        Some(true),
        "a component picked with the form open"
    );
    assert!(h.text_at("Auto Scale Z").is_some(), "{:?}", h.texts());
    let top = |h: &Harness| h.doc().components[&EntityId(1)].height_range().unwrap().1;
    let before = top(&h);
    h.set_form_value("/scale_z", "auto_scale_z".into());
    h.set_form_value("/width", 32.0.into());
    h.frame(vec![]);
    click_button(&mut h, "Apply");
    assert!((top(&h) - 2.0 * before).abs() < 0.2, "{}", top(&h));
}

#[test]
fn the_import_form_lifts_aligns_and_follows_a_drag_as_it_goes() {
    let mut h = Harness::new();
    let file = pyramid_stl("align");
    h.import(&file);
    h.frame(vec![]);
    h.frame(vec![]);
    // centered, the corner it gives is shown, for the numbers to move it from there
    let (area, thickness) = (h.doc().job.area(), h.doc().job.thickness);
    let placing = |h: &Harness| h.form_value("placing").clone();
    let p = placing(&h);
    assert_eq!(p["center"], false);
    let x0 = p["position"]["x"].as_f64().unwrap();
    assert!((x0 - (area.center().x - 10.0)).abs() < 0.01, "{p}");
    let top = |h: &Harness| {
        let k = h.doc().components.values().next().unwrap();
        k.height_range().unwrap().1
    };
    let cell = h.doc().job.model_cell();
    // a depth past the model's 5 mm lifts it off the plane, and stays
    assert!(thickness > 8.0, "{thickness}");
    h.set_form_value("/placing/depth_below_top", Value::from(8.0));
    h.frame(vec![]);
    assert_eq!(placing(&h)["depth_below_top"], 8.0, "not set back");
    assert!((top(&h) - 8.0).abs() < 2.0 * cell, "{}", top(&h));
    // Height ▸ Middle puts it half way up the material
    let over = h.text_at("Orientate 3D Model").unwrap();
    let middle = h.scroll_to(over, "Middle").expect("the height buttons");
    h.click(middle, Modifiers::NONE);
    h.frame(vec![]);
    let half = f64::midpoint(5.0, thickness);
    let depth = placing(&h)["depth_below_top"].as_f64().unwrap();
    assert!((depth - half).abs() < 0.01, "{depth}");
    assert!((top(&h) - half).abs() < 2.0 * cell, "{}", top(&h));
    // a dragged number moves the model while the button is held, the drag one undo
    let origin = |h: &Harness| h.doc().components.values().next().unwrap().origin.x;
    let undo_from = h.undo_steps();
    let held = h.text_at("Align in Material").unwrap();
    h.press(held, true, Modifiers::NONE);
    for step in 1..=3 {
        let x = x0 + 5.0 * f64::from(step);
        h.set_form_value("/placing/position/x", Value::from(x));
        h.frame(vec![]);
        assert!((origin(&h) - x).abs() < cell, "moved as it goes: {step}");
    }
    h.press(held, false, Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(h.undo_steps(), undo_from + 1, "one undo");
    assert_eq!(h.doc().components.len(), 1);
    h.undo();
    assert!((origin(&h) - x0).abs() < cell, "back where it was");
    // every section's numbers so: Interactive Rotation turns it as the drag goes
    let wide = |h: &Harness| {
        let k = h.doc().components.values().next().unwrap();
        k.cell * f64::from(u32::try_from(k.columns).unwrap())
    };
    assert!((wide(&h) - 20.0).abs() < 2.0 * cell);
    h.press(held, true, Modifiers::NONE);
    h.set_form_value("/turn/z", Value::from(90.0));
    h.frame(vec![]);
    assert!((wide(&h) - 10.0).abs() < 2.0 * cell, "turned while held");
    h.press(held, false, Modifiers::NONE);
    let _ = std::fs::remove_file(file);
}

#[test]
fn the_window_is_titled_cut_craft() {
    let h = Harness::new();
    assert_eq!(h.window_title(), "Untitled - PowerWhittle");
}

#[test]
fn tab_moves_a_visible_focus_through_the_controls() {
    let mut h = Harness::new();
    h.frame(vec![]);
    assert_eq!(focus_ring(&h.ctx), None, "nothing focused yet");
    h.frame(vec![key(Key::Tab)]);
    h.frame(vec![]);
    let first = focus_ring(&h.ctx).expect("Tab focuses a control, ringed");
    h.frame(vec![key(Key::Tab)]);
    h.frame(vec![]);
    let second = focus_ring(&h.ctx).expect("the next control");
    assert_ne!(first, second, "Tab moves on");
}

#[test]
fn auto_rotates_speed_is_kept_with_the_options() {
    let o = crate::options::Options::default().view_3d;
    assert!(
        (o.spin_speed() - 20.0).abs() < 1e-9,
        "a slow turn to start with"
    );
    let wild = crate::options::View3d {
        spin_speed: 1000.0,
        ..o.clone()
    };
    assert!((wild.spin_speed() - 90.0).abs() < 1e-9);
    let slow = crate::options::View3d {
        spin_speed: 0.0,
        ..o
    };
    assert!((slow.spin_speed() - 2.0).abs() < 1e-9);
}

#[test]
fn a_copy_pasted_on_its_original_shows_its_common_lines_in_red() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 20.0, 10.0);
    let red = |h: &mut Harness| {
        h.frame(vec![]);
        let colour = egui::epaint::ColorMode::Solid(h.ctx.global_style().visuals.error_fg_color);
        h.shapes
            .iter()
            .filter(|c| matches!(&c.shape, egui::Shape::Path(p) if p.stroke.color == colour))
            .count()
    };
    let before = red(&mut h);
    h.invoke("copy");
    h.invoke("paste");
    // pasted in place, on top of the original: each of both rectangles' four sides
    assert_eq!(red(&mut h), before + 8);
    h.invoke("undo");
    assert_eq!(red(&mut h), before, "gone with the copy");
}

#[test]
fn draw_circle_from_edge_takes_the_drag_as_the_diameter() {
    let mut h = Harness::new();
    h.invoke("draw_circle_from_edge");
    h.frame(vec![]);
    assert_eq!(h.current_tool(), "Draw Circle from Edge");
    h.drag(h.at(20.0, 50.0), h.at(60.0, 50.0));
    let b = h.doc().vectors.values().last().expect("drawn").bounds();
    assert!(
        (b.min.x - 20.0).abs() < 0.5 && (b.max.x - 60.0).abs() < 0.5,
        "{b:?}"
    );
    assert!(
        (b.min.y - 30.0).abs() < 0.5 && (b.max.y - 70.0).abs() < 0.5,
        "{b:?}"
    );
}

#[test]
fn draw_rectangle_from_center_drags_from_the_middle_out() {
    let mut h = Harness::new();
    h.invoke("draw_rectangle_from_center");
    h.frame(vec![]);
    h.drag(h.at(50.0, 50.0), h.at(70.0, 60.0));
    let b = h.doc().vectors.values().last().expect("drawn").bounds();
    assert!(
        (b.min.x - 30.0).abs() < 0.5 && (b.max.x - 70.0).abs() < 0.5,
        "{b:?}"
    );
    assert!(
        (b.min.y - 40.0).abs() < 0.5 && (b.max.y - 60.0).abs() < 0.5,
        "{b:?}"
    );
}

#[test]
fn the_gadgets_menu_runs_a_lua_gadget_as_one_undo_step() {
    let mut h = Harness::new();
    let gadgets = h.menu_items("Gadgets");
    let hole_pattern = leaf(gadgets, &["Hole Pattern"]).action.clone();
    assert!(gadgets.iter().any(|i| i.name == "My Gadgets"));
    assert!(h.available(&hole_pattern));
    h.invoke(&hole_pattern);
    let mut params = h.form_settings().clone();
    assert_eq!(params["count"], 6, "the gadget's own default");
    params["count"] = serde_json::json!(8);
    let before = h.doc().vectors.len();
    h.apply_form(&hole_pattern, &params).unwrap();
    assert_eq!(h.doc().vectors.len(), before + 8);
    h.close_form();
    h.invoke("undo");
    assert_eq!(h.doc().vectors.len(), before, "one Undo takes all 8 away");
}

#[test]
fn an_embellishment_follows_its_settings_in_place_and_one_undo_takes_it_away() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 160.0, 120.0);
    let shape: Vec<EntityId> = h.doc().vectors.keys().copied().collect();
    h.select(shape.iter().copied());
    h.invoke("embellish");
    h.frame(vec![]);
    let mut params = h.form_settings().clone();
    h.set_form_settings(params.clone());
    h.apply_form("embellish", &params).unwrap();
    let pieces = |h: &Harness| -> std::collections::BTreeSet<EntityId> {
        h.doc()
            .vectors
            .keys()
            .filter(|id| !shape.contains(id))
            .copied()
            .collect()
    };
    let first = pieces(&h);
    assert!(first.len() > 20, "ornament made");
    assert_eq!(h.doc().components.len(), 1, "and its carving");
    let outlines = |h: &Harness| -> Vec<String> {
        let mut all: Vec<String> = pieces(h)
            .iter()
            .map(|id| format!("{:?}", h.doc().vectors[id]))
            .collect();
        all.sort();
        all
    };
    let first_outlines = outlines(&h);
    let undo_depth = h.undo_steps();
    // a new design takes the place of the first, live, rather than adding another
    params["seed"] = 99.into();
    h.set_form_settings(params.clone());
    h.frame(vec![]);
    assert!(
        !pieces(&h).is_empty() && outlines(&h) != first_outlines,
        "made again"
    );
    assert_eq!(h.doc().components.len(), 1, "one carving still");
    assert_eq!(h.undo_steps(), undo_depth, "in place of the first");
    // Apply with the same settings has nothing more to do
    let second = pieces(&h);
    h.apply_form("embellish", &params).unwrap();
    assert_eq!(pieces(&h), second);
    // one undo leaves the shape as it was
    h.invoke("undo");
    assert!(pieces(&h).is_empty());
    assert!(h.doc().components.is_empty());
}

#[test]
fn a_fill_follows_its_settings_in_place_and_one_undo_takes_it_away() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 100.0, 100.0);
    let square: Vec<EntityId> = h.doc().vectors.keys().copied().collect();
    h.select(square.iter().copied());
    h.invoke("vector_texture");
    h.frame(vec![]);
    let mut params = h.form_settings().clone();
    params["style"] = "snowflakes".into();
    h.set_form_settings(params.clone());
    h.apply_form("vector_texture", &params).unwrap();
    let fill = |h: &Harness| -> std::collections::BTreeSet<EntityId> {
        h.doc()
            .vectors
            .keys()
            .filter(|id| !square.contains(id))
            .copied()
            .collect()
    };
    let first = fill(&h);
    assert!(first.len() > 3, "snowflakes made");
    let shapes = |h: &Harness| -> Vec<String> {
        let mut all: Vec<String> = fill(h)
            .iter()
            .map(|id| format!("{:?}", h.doc().vectors[id]))
            .collect();
        all.sort();
        all
    };
    let first_shapes = shapes(&h);
    let undo_depth = h.undo_steps();
    // a new variation takes the place of the fill, live, rather than adding another
    params["seed"] = 99.into();
    h.set_form_settings(params.clone());
    h.frame(vec![]);
    let second = fill(&h);
    assert!(
        !second.is_empty() && shapes(&h) != first_shapes,
        "made again"
    );
    assert_eq!(h.undo_steps(), undo_depth, "in place of the first");
    // and Apply with the same settings has nothing more to do
    h.apply_form("vector_texture", &params).unwrap();
    assert_eq!(fill(&h), second);
    // one undo leaves the square as it was
    h.invoke("undo");
    assert!(fill(&h).is_empty());
    assert_eq!(h.doc().vectors.len(), 1);
    // with another shape picked, Apply fills it too and keeps the first fill
    h.invoke("redo");
    h.rectangle(120.0, 10.0, 80.0, 80.0);
    let kept = fill(&h);
    h.invoke("vector_texture");
    h.frame(vec![]);
    h.set_form_settings(params.clone());
    h.apply_form("vector_texture", &params).unwrap();
    assert!(fill(&h).is_superset(&kept), "the first fill stays");
}

#[test]
fn the_other_units_can_be_chosen_and_set_size_opened() {
    let mut h = Harness::new();
    h.import(&unitless_dxf("units-other"));
    h.frame(vec![]);
    h.frame(vec![]);
    h.click(
        h.text_at("Millimeters: 6.0 mm by 6.0 mm (too small to see)")
            .unwrap(),
        Modifiers::NONE,
    );
    h.click(h.text_at("Zoom and Set Size…").unwrap(), Modifiers::NONE);
    h.frame(vec![]);
    assert!((drawn_width(&h) - 6.0).abs() < 1e-6, "{}", drawn_width(&h));
    assert_eq!(h.form_id(), Some("set_size"));
}

#[test]
fn ctrl_alt_s_saves_a_numbered_copy_and_leaves_the_file_as_it_was() {
    let mut h = Harness::new();
    let dir = std::env::temp_dir().join(format!("cut-craft-increment-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let job = dir.join("Sign.ccjob");
    std::fs::write(&job, b"earlier").unwrap();
    h.given_job_path(job.clone());
    let held = Modifiers::COMMAND | Modifiers::ALT;
    h.frame_holding(held, vec![key_with(Key::S, held)]);
    assert!(
        std::fs::read(&job).unwrap() == b"earlier",
        "the earlier file is kept, not saved over"
    );
    assert!(dir.join("Sign_1.ccjob").is_file(), "a numbered copy");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn cut_craft_opens_to_a_blank_job_unless_classic_startup_flow_is_ticked() {
    let mut h = Harness::at_start();
    h.given_options(|o| {
        o.default_job = Some(powerwhittle_core::document::Job {
            width: 1220.0,
            height: 610.0,
            ..Default::default()
        });
    });
    h.start_up();
    h.frame(vec![]);
    h.frame(vec![]);
    assert_eq!(h.screen(), Screen::Job);
    assert!(h.form_id().is_none(), "nothing to fill in first");
    assert_eq!((h.doc().job.width, h.doc().job.height), (1220.0, 610.0));
    assert!(!h.has_unsaved_changes(), "nothing to save yet");
    assert!(
        h.text_at(views::EMPTY_SHEET_SAMPLE).is_some(),
        "ready to draw on, the sample a click away"
    );
    // the old start, as a setting
    let mut h = Harness::at_start();
    h.given_options(|o| o.job_defaults.classic_startup = true);
    h.start_up();
    assert_eq!(h.screen(), Screen::Start);
}

/// Draws "HI" in the test font: its letters are selected.
fn hi_text(h: &mut Harness) {
    let mut text = h.default_settings("draw_text");
    text["text"] = "HI".into();
    text["font"] = "Test Boxes".into();
    h.run("draw_text", &text).unwrap();
    h.close_form();
}

/// Set Size on the selection with `width` and `height`, Link XY ticked or not.
fn set_size(h: &mut Harness, width: f64, height: f64, link: bool) {
    let mut p = h.opening_settings("set_size");
    p["keep_proportions"] = link.into();
    p["width"] = width.into();
    p["height"] = height.into();
    h.run("set_size", &p).unwrap();
}

/// Edit Text on the selected text, OK'd as it opens: the text made again from its settings.
fn edit_text_again(h: &mut Harness) {
    h.invoke("edit_text");
    assert_eq!(h.form_id(), Some("draw_text"));
    let again = h.form_settings().clone();
    h.run("draw_text", &again).unwrap();
    h.close_form();
}

fn near_rect(a: powerwhittle_core::geometry::Rect, b: powerwhittle_core::geometry::Rect) -> bool {
    a.min.distance(b.min) < 1e-6 && a.max.distance(b.max) < 1e-6
}

/// #1022: text sized with its proportions kept stays text, at its new size: Edit Text
/// makes it again where it is now, not at the size it was drawn.
#[test]
fn set_size_keeps_text_editable_at_its_new_size() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let drawn = h.doc().selection_bounds().unwrap();
    set_size(&mut h, drawn.size().x * 2.0, 0.0, true);
    let sized = h.doc().selection_bounds().unwrap();
    assert!(
        (sized.size().x - drawn.size().x * 2.0).abs() < 1e-9,
        "{sized:?}"
    );
    assert_eq!(h.doc().texts.len(), 1, "still text");
    edit_text_again(&mut h);
    let edited = h.doc().selection_bounds().unwrap();
    assert!(near_rect(edited, sized), "{edited:?} was {sized:?}");
    // the same with Link XY off, both sides grown by the same share
    set_size(&mut h, sized.size().x * 1.5, sized.size().y * 1.5, false);
    let sized = h.doc().selection_bounds().unwrap();
    assert_eq!(h.doc().texts.len(), 1, "still text");
    edit_text_again(&mut h);
    assert!(near_rect(h.doc().selection_bounds().unwrap(), sized));
}

/// Text stretched more one way than the other can't be made again by Draw Text, so it
/// becomes curves, and Set Size says so.
#[test]
fn set_size_says_it_turns_text_stretched_unevenly_into_curves() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let drawn = h.doc().selection_bounds().unwrap();
    set_size(&mut h, drawn.size().x * 2.0, drawn.size().y, false);
    let sized = h.doc().selection_bounds().unwrap();
    assert!(
        (sized.size().x - drawn.size().x * 2.0).abs() < 1e-9,
        "{sized:?}"
    );
    assert!(h.doc().texts.is_empty(), "curves now");
    let note = h.tool_note().unwrap_or_default().to_owned();
    assert!(note.contains("curves"), "{note:?}");
    // the status bar says it too, and so what the Web API answers
    assert!(
        h.status_message().contains("curves"),
        "{}",
        h.status_message()
    );
    assert!(!h.available("edit_text"));
}

/// Each kind of text (in a box, arched, with letters of their own sizes, kerned, fitted in a
/// shape, laid on a curve) sized evenly stays text, and is made again just where it is now.
#[test]
fn set_size_keeps_every_kind_of_text_editable() {
    let kinds: [(&str, serde_json::Value); 5] = [
        (
            "in a box",
            serde_json::json!({"mode": "text_in_a_box", "box_size": {"x": 40.0, "y": 15.0}}),
        ),
        ("arched", serde_json::json!({"arc": 90.0})),
        (
            "sized letters",
            serde_json::json!({"styles": [{"start": 0, "end": 1, "size": 18.0}]}),
        ),
        (
            "kerned",
            serde_json::json!({"spacing": {"kerning": [[0, 0, 3.0]], "line_pitch": 1.0}}),
        ),
        (
            "in a shape",
            serde_json::json!({"mode": "in_a_shape", "border": 10.0}),
        ),
    ];
    for (kind, settings) in kinds {
        let mut h = Harness::new();
        if kind == "in a shape" {
            h.rectangle(0.0, 0.0, 60.0, 30.0);
        }
        let mut text = h.default_settings("draw_text");
        text["text"] = "HI".into();
        text["font"] = "Test Boxes".into();
        for (key, value) in settings.as_object().unwrap() {
            text[key] = value.clone();
        }
        h.run("draw_text", &text).unwrap();
        h.close_form();
        let letters = h.doc().selection.clone();
        assert!(!letters.is_empty(), "{kind}: drawn");
        let drawn = h.doc().selection_bounds().unwrap();
        set_size(&mut h, drawn.size().x * 2.0, 0.0, true);
        let sized = h.doc().selection_bounds().unwrap();
        assert_eq!(h.doc().texts.len(), 1, "{kind}: still text");
        edit_text_again(&mut h);
        let edited = h.doc().selection_bounds().unwrap();
        // text in a shape is fitted to it again, its letter height searched to 0.01 mm
        let within = if kind == "in a shape" { 0.05 } else { 1e-6 };
        let off = edited
            .min
            .distance(sized.min)
            .max(edited.max.distance(sized.max));
        assert!(off < within, "{kind}: {edited:?} was {sized:?}");
    }
}

/// Text laid on a curve, sized evenly, is laid again on its curve sized with it.
#[test]
fn set_size_keeps_text_on_a_curve_on_its_curve() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let letters: Vec<_> = h.doc().selection.iter().copied().collect();
    h.rectangle(0.0, -40.0, 80.0, 20.0);
    let curve: Vec<_> = h.doc().selection.iter().copied().collect();
    h.app.select(letters.iter().chain(&curve).copied(), false);
    let laid = h.opening_settings("text_on_a_curve");
    h.run("text_on_a_curve", &laid).unwrap();
    h.close_form();
    let group = *h.doc().texts.keys().next().unwrap();
    let on_it = h.doc().group_members_of(group);
    h.app.select(on_it, false);
    let drawn = h.doc().selection_bounds().unwrap();
    set_size(&mut h, drawn.size().x * 2.0, 0.0, true);
    let sized = h.doc().selection_bounds().unwrap();
    assert_eq!(h.doc().texts.len(), 1, "still text");
    let again = h.opening_settings("text_on_a_curve");
    h.run("text_on_a_curve", &again).unwrap();
    h.close_form();
    let laid_again = h.doc().group_members_of(group);
    h.app.select(laid_again, false);
    let remade = h.doc().selection_bounds().unwrap();
    assert!(near_rect(remade, sized), "{remade:?} was {sized:?}");
}

/// Sizing only some letters of a text can't be made again from its settings either: it
/// becomes curves, and Set Size says so.
#[test]
fn set_size_of_some_letters_turns_the_text_into_curves() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let first = *h.doc().selection.iter().next().unwrap();
    // one letter alone, as picking inside the group can leave it
    h.app.doc.selection.clear();
    h.app.doc.selection.insert(first);
    assert_eq!(h.doc().selection.len(), 1, "one letter selected");
    let drawn = h.doc().selection_bounds().unwrap();
    set_size(&mut h, drawn.size().x * 2.0, 0.0, true);
    assert!(h.doc().texts.is_empty(), "curves now");
    let note = h.tool_note().unwrap_or_default().to_owned();
    assert!(note.contains("curves"), "{note:?}");
}

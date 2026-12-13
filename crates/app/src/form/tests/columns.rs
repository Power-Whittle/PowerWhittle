//! Numbers standing under a row of named pictures (`x-under`).

use super::*;

fn turn_form() -> Vec<Field> {
    fields(&serde_json::json!({
        "type": "object",
        "properties": {
            "turn": {
                "type": "object",
                "title": "Interactive Rotation",
                "x-section": true,
                "properties": {
                    "mode": { "enum": ["view", "xyz", "x", "y", "z"], "x-widget": "named-icons" },
                    "x": { "type": "number", "x-unit": "deg", "x-under": "mode" },
                    "y": { "type": "number", "x-unit": "deg", "x-under": "mode" },
                    "z": { "type": "number", "x-unit": "deg", "x-under": "mode" }
                }
            }
        }
    }))
}

/// Where X, Y and Z were drawn on a form `width` points wide.
fn placed(width: f32) -> [egui::Rect; 3] {
    let f = turn_form();
    let mut params =
        serde_json::json!({ "turn": { "mode": "view", "x": 0.0, "y": 0.0, "z": 0.0 } });
    let ctx = egui::Context::default();
    crate::marks::switch_on(&ctx);
    let picture = |_: &str| None;
    let look = Look {
        units: Units::Mm,
        picture: &picture,
        material: powerwhittle_core::calc::Values::default(),
        tool: None,
        group_end: None,
        materials: None,
        job_material: "",
        pattern: None,
        cuts: false,
    };
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width, 800.0),
        )),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| show(ui, &f, &mut params, &look));
    });
    out.textures_delta.clear();
    ["x", "y", "z"]
        .map(|k| crate::marks::get(&ctx, &format!("field:{k}")).expect("each number is drawn"))
}

#[test]
fn numbers_marked_under_a_choice_stand_in_one_row_under_their_own_pictures() {
    let [x, y, z] = placed(600.0);
    assert!((x.top() - y.top()).abs() < 1.0 && (y.top() - z.top()).abs() < 1.0);
    // one column apart each, after the two pictures with no number (view, xyz)
    let step = y.left() - x.left();
    assert!(step > 20.0, "side by side: {x:?} {y:?}");
    assert!((z.left() - y.left() - step).abs() < 1.0);
    assert!(
        x.left() > step * 1.9,
        "X stands under the third picture: {x:?}"
    );
}

#[test]
fn numbers_under_a_choice_stack_as_before_when_the_form_is_too_narrow() {
    let [x, y, z] = placed(150.0);
    assert!(y.top() > x.top() && z.top() > y.top());
}

#[test]
fn a_size_has_x_and_y_in_a_row_under_its_picture_z_beside_it_and_a_padlock_in_its_title() {
    let f = fields(&serde_json::json!({
        "type": "object",
        "properties": {
            "size": {
                "type": "object",
                "title": "Model Size",
                "x-section": true,
                "x-icon": "import/model_size_xyz.svg",
                "properties": {
                    "keep": { "type": "boolean", "x-enable-when": { "open": "true" } },
                    "x": { "type": "number", "x-unit": "mm", "x-under": "picture" },
                    "y": { "type": "number", "x-unit": "mm", "x-under": "picture" },
                    "z": { "type": "number", "x-unit": "mm" },
                    "open": { "type": "boolean", "title": "Size", "x-widget": "padlock" }
                }
            }
        }
    }));
    let mut params = serde_json::json!({ "size": {
        "keep": true, "x": 10.0, "y": 20.0, "z": 5.0, "open": false
    } });
    let ctx = egui::Context::default();
    crate::marks::switch_on(&ctx);
    let picture = |_: &str| None;
    let look = Look {
        units: Units::Mm,
        picture: &picture,
        material: powerwhittle_core::calc::Values::default(),
        tool: None,
        group_end: None,
        materials: None,
        job_material: "",
        pattern: None,
        cuts: false,
    };
    let draw = |params: &mut Value, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| show(ui, &f, params, &look));
        });
        out.textures_delta.clear();
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect::<Vec<String>>()
    };
    let texts = draw(&mut params, vec![]);
    assert!(texts.iter().any(|t| t == "🔒 Size locked"), "{texts:?}");
    let at = |k: &str| crate::marks::get(&ctx, &format!("field:{k}")).expect("drawn");
    let (x, y, z, padlock) = (at("x"), at("y"), at("z"), at("open"));
    assert!(
        (x.top() - y.top()).abs() < 1.0,
        "X and Y in one row: {x:?} {y:?}"
    );
    assert!(y.left() > x.right(), "Y beside X");
    assert!(
        z.bottom() <= x.top(),
        "Z above them, beside the picture: {z:?} {x:?}"
    );
    assert!(
        padlock.bottom() <= z.top(),
        "the padlock in the title: {padlock:?}"
    );
    // the padlock opens with a click: shown open, and the tick on
    let on = padlock.center();
    draw(&mut params, vec![egui::Event::PointerMoved(on)]);
    for pressed in [true, false] {
        let button = egui::Event::PointerButton {
            pos: on,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        draw(&mut params, vec![button]);
    }
    assert_eq!(
        params["size"]["open"],
        Value::Bool(true),
        "opened by a click"
    );
    let texts = draw(&mut params, vec![]);
    assert!(texts.iter().any(|t| t == "🔓 Size unlocked"), "{texts:?}");
}

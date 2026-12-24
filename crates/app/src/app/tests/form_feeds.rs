//! The feeds on a toolpath's form: what they are for, Pick Material…, and the cut results.

use super::*;
use crate::app::form_feeds::Ask;
use powerwhittle_core::document::{Layer, LayerId};
use powerwhittle_core::feeds_speeds::CutResult;

const BIT: &str = "6 mm End Mill";
const WALNUT: &str = "Walnut";
const ALUMINIUM: &str = "Aluminium 6061";

/// The job's material named as Job Setup's is.
fn job_material(h: &mut Harness, name: &str) {
    h.given_document(|doc| doc.sheets[0].material = name.into());
    h.frame(vec![]);
}

/// A pocket form open on a square, in a job of `material`.
fn pocket_in(material: &str) -> Harness {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 60.0, 60.0);
    let id = *h.doc().vectors.keys().next_back().unwrap();
    h.select([id]);
    job_material(&mut h, material);
    h.invoke("pocket_toolpath");
    h.choose_tool(BIT);
    // the page it is on slides out
    for _ in 0..4 {
        h.frame(vec![]);
    }
    h
}

fn feed(h: &Harness) -> f64 {
    h.form_value("tool")["feed_rate"].as_f64().unwrap()
}

fn line(h: &Harness) -> (String, bool) {
    h.form_feeds_line().expect("a line under the bit")
}

#[test]
fn a_form_opens_with_the_feeds_for_the_jobs_material() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 60.0, 60.0);
    h.invoke("pocket_toolpath");
    let own = h.form_value("tool").clone();
    h.close_form();
    job_material(&mut h, ALUMINIUM);
    h.invoke("pocket_toolpath");
    let fed = h.form_value("tool").clone();
    assert_eq!(own["name"], fed["name"]);
    assert_ne!(own["feed_rate"], fed["feed_rate"], "nothing was pressed");
    let (said, unsure) = line(&h);
    assert!(said.contains(ALUMINIUM) && !unsure, "{said}");
}

#[test]
fn the_feeds_follow_the_material_while_the_form_is_open() {
    let mut h = pocket_in(WALNUT);
    let walnut = feed(&h);
    job_material(&mut h, ALUMINIUM);
    let metal = feed(&h);
    assert!((walnut - metal).abs() > 1.0, "{walnut} {metal}");
    job_material(&mut h, WALNUT);
    assert!((feed(&h) - walnut).abs() < 1e-6);
}

#[test]
fn a_thinner_stepover_feeds_faster_and_keeps_the_stepover() {
    let mut h = pocket_in(WALNUT);
    // Manual: Auto feeds by its own bite, whatever the stepover
    h.set_form_value("/clearing", "manual".into());
    h.frame(vec![]);
    let wide = feed(&h);
    let thin = h.form_value("tool")["stepover"].as_f64().unwrap() / 4.0;
    h.set_form_value("/tool/stepover", thin.into());
    h.frame(vec![]);
    assert!(feed(&h) > wide, "{} {wide}", feed(&h));
    assert_eq!(h.form_value("tool")["stepover"].as_f64(), Some(thin));
}

#[test]
fn with_no_material_the_line_warns_and_pick_material_names_the_jobs() {
    let mut h = pocket_in("");
    let own = feed(&h);
    let (said, unsure) = line(&h);
    assert!(said.starts_with("No material set") && unsure, "{said}");
    assert!(h.text_at(&said).is_some(), "drawn under the bit");
    assert!(h.offers_material());
    h.press_form_feeds(Ask::Material(WALNUT.into()));
    assert_eq!(h.doc().job_material(), WALNUT);
    assert!((feed(&h) - own).abs() > 1.0, "and the feeds are for it");
    let (said, unsure) = line(&h);
    assert!(said.contains(WALNUT) && !unsure, "{said}");
    assert!(!h.offers_material());
    // the form's Cancel keeps it: it is the job's
    h.cancel_form();
    assert_eq!(h.doc().job_material(), WALNUT);
}

#[test]
fn a_layer_naming_an_unknown_material_is_the_one_changed() {
    let mut h = pocket_in(WALNUT);
    let id = *h.doc().vectors.keys().next_back().unwrap();
    let layer = LayerId(9);
    let mut signs = Layer::new(layer, "Letters");
    signs.material = "Unobtainium".into();
    h.given_document(|doc| {
        doc.layers.push(signs);
        doc.vector_layers.insert(id, layer);
    });
    h.frame(vec![]);
    let (said, unsure) = line(&h);
    assert!(said.contains("Unobtainium") && unsure, "{said}");
    h.press_form_feeds(Ask::Material(ALUMINIUM.into()));
    let named = |h: &Harness| {
        let layer = h.doc().layers.iter().find(|l| l.id == layer).unwrap();
        layer.material.clone()
    };
    assert_eq!(named(&h), ALUMINIUM);
    assert_eq!(h.doc().job_material(), WALNUT, "the job's stays");
    assert!(!line(&h).1);
}

#[test]
fn an_edited_toolpath_keeps_its_feeds_until_told_to_take_new_ones() {
    let mut h = pocket_in(WALNUT);
    h.calculate_form();
    let walnut = feed(&h);
    h.close_form();
    job_material(&mut h, ALUMINIUM);
    let id = *h.doc().toolpaths.keys().next().unwrap();
    h.select_toolpath(id);
    h.edit_toolpath();
    h.frame(vec![]);
    assert!((feed(&h) - walnut).abs() < 1e-6, "as it was made");
    assert!(h.offers_these_feeds());
    h.press_form_feeds(Ask::UseThese);
    assert!((feed(&h) - walnut).abs() > 1.0);
    assert!(!h.offers_these_feeds());
}

#[test]
fn a_cut_result_moves_the_feed_once_for_each_cut() {
    let mut h = pocket_in(WALNUT);
    assert_eq!(h.cut_results(), None, "nothing calculated, so nothing cut");
    h.calculate_form();
    assert_eq!(h.cut_results(), Some(true));
    let before = feed(&h);
    h.press_form_feeds(Ask::Result(CutResult::ChatterOrBogging));
    let slower = feed(&h);
    assert!(slower < before, "{slower} {before}");
    // the same cut is not reported twice: the new feeds are cut first
    assert_eq!(h.cut_results(), Some(false));
    h.press_form_feeds(Ask::Result(CutResult::ChatterOrBogging));
    assert!((feed(&h) - slower).abs() < 1e-6);
    h.press_form_feeds(Ask::Undo);
    assert!((feed(&h) - before).abs() < 1e-6, "taken back");
    let kept = &h.tool_database().get(BIT).unwrap().nudges;
    assert!(kept.is_empty(), "{kept:?}");
}

#[test]
fn a_toolpath_opened_again_after_cutting_takes_the_result() {
    let mut h = pocket_in(WALNUT);
    // Manual: Auto already feeds as fast as its bit's thickest chip allows
    h.set_form_value("/clearing", "manual".into());
    h.frame(vec![]);
    h.calculate_form();
    h.close_form();
    h.select([]);
    let id = *h.doc().toolpaths.keys().next().unwrap();
    h.select_toolpath(id);
    h.edit_toolpath();
    h.frame(vec![]);
    assert_eq!(h.cut_results(), Some(true));
    let before = feed(&h);
    h.press_form_feeds(Ask::Result(CutResult::BurnOrDust));
    assert!(feed(&h) > before);
    h.calculate_form();
    let made = h.doc().toolpaths[&id].tool.feed_rate;
    assert!(made > before, "{made} {before}");
    assert_eq!(h.cut_results(), Some(true), "the next cut can be reported");
}

#[test]
fn a_clean_cut_marks_the_bit_proven_in_that_material_only() {
    let mut h = pocket_in(WALNUT);
    h.calculate_form();
    let before = feed(&h);
    h.press_form_feeds(Ask::Result(CutResult::Clean));
    assert!((feed(&h) - before).abs() < 1e-6, "the numbers stay");
    let nudges = h.tool_database().get(BIT).unwrap().nudges.clone();
    assert_eq!(nudges.len(), 1);
    assert!(nudges[0].proven && nudges[0].material == WALNUT);
    assert!(
        h.text_at("Proven: you had a clean cut with these numbers")
            .is_some()
    );
}

#[test]
fn cut_results_wait_while_a_window_holds_the_same_numbers() {
    let mut h = pocket_in(WALNUT);
    h.calculate_form();
    h.open_materials_library();
    assert_eq!(h.cut_results(), Some(false));
    h.press_form_feeds(Ask::Result(CutResult::BurnOrDust));
    assert_eq!(h.tool_database().get(BIT).unwrap().nudges, vec![]);
}

#[test]
fn a_laser_and_a_drawing_tool_have_no_feeds_line() {
    let mut h = Harness::new();
    h.invoke("draw_circle");
    assert_eq!(h.form_feeds_line(), None);
    h.close_form();
    h.rectangle(10.0, 10.0, 20.0, 20.0);
    h.invoke("laser_cut_fill_toolpath");
    assert_eq!(h.form_feeds_line(), None);
}

/// Clicks `text` where it is drawn, as a person does.
fn click_text(h: &mut Harness, text: &str) {
    let at = h
        .text_at(text)
        .unwrap_or_else(|| panic!("{text} not shown"));
    h.click(at, Modifiers::NONE);
    h.frame(vec![]);
}

#[test]
fn the_drawn_buttons_do_what_they_say() {
    let mut h = pocket_in("");
    click_text(&mut h, "Pick Material…");
    click_text(&mut h, "Balsa");
    assert_eq!(h.doc().job_material(), "Balsa");
    let balsa = feed(&h);
    h.calculate_form();
    h.frame(vec![]);
    click_text(&mut h, "Chatter, tear-out or bogging");
    assert!(feed(&h) < balsa, "{} {balsa}", feed(&h));
    click_text(&mut h, "Undo Last Result");
    assert!((feed(&h) - balsa).abs() < 1e-6);
    // the same toolpath opened again once the board is another
    h.close_form();
    job_material(&mut h, ALUMINIUM);
    let id = *h.doc().toolpaths.keys().next().unwrap();
    h.select_toolpath(id);
    h.edit_toolpath();
    for _ in 0..4 {
        h.frame(vec![]);
    }
    assert!((feed(&h) - balsa).abs() < 1e-6);
    click_text(&mut h, "Use These Feeds");
    assert!((feed(&h) - balsa).abs() > 1.0);
}

#[test]
fn pick_material_replaces_a_class_named_for_the_job() {
    let mut h = pocket_in("Wood");
    assert!(h.offers_material(), "{:?}", line(&h));
    h.press_form_feeds(Ask::Material(WALNUT.into()));
    assert_eq!(h.doc().job_material(), WALNUT);
    assert!(!h.offers_material());
}

/// The vector under the open form put on a layer named Letters of `material`, beside a layer
/// of walnut; its id.
fn on_letters(h: &mut Harness, material: &str) -> LayerId {
    let id = *h.doc().vectors.keys().next_back().unwrap();
    let mut letters = Layer::new(LayerId(9), "Letters");
    letters.material = material.into();
    let mut border = Layer::new(LayerId(10), "Border");
    border.material = WALNUT.into();
    h.given_document(|doc| {
        doc.layers.extend([letters, border]);
        doc.vector_layers.insert(id, LayerId(9));
    });
    h.frame(vec![]);
    LayerId(9)
}

fn layer_material(h: &Harness, layer: LayerId) -> String {
    h.doc().layer(layer).unwrap().material.clone()
}

#[test]
fn a_layer_without_a_material_beside_one_with_is_named() {
    let mut h = pocket_in("");
    let letters = on_letters(&mut h, "");
    assert_eq!(
        line(&h),
        (
            "Layer Letters has no material: using this bit's own feeds and speeds".into(),
            true
        )
    );
    h.press_form_feeds(Ask::Material(ALUMINIUM.into()));
    assert_eq!(h.doc().job_material(), ALUMINIUM);
    assert_eq!(layer_material(&h, letters), "", "it cuts the job's");
    let (said, unsure) = line(&h);
    assert!(said.contains(ALUMINIUM) && !unsure, "{said}");
}

#[test]
fn an_unknown_job_material_is_replaced_and_the_layer_still_follows_it() {
    let mut h = pocket_in("Unobtainium");
    let letters = on_letters(&mut h, "");
    assert!(line(&h).1);
    h.press_form_feeds(Ask::Material(ALUMINIUM.into()));
    assert_eq!(h.doc().job_material(), ALUMINIUM);
    assert_eq!(layer_material(&h, letters), "");
    assert!(!line(&h).1);
}

#[test]
fn a_finer_stepover_stays_when_the_bit_library_changes() {
    let mut h = pocket_in(WALNUT);
    let listed = h.form_value("tool")["stepover"].as_f64().unwrap();
    h.set_form_value("/tool/stepover", (listed / 4.0).into());
    h.frame(vec![]);
    h.invoke("tool_database");
    h.keep_bit_library();
    h.frame(vec![]);
    assert_eq!(
        h.form_value("tool")["stepover"].as_f64(),
        Some(listed / 4.0)
    );
}

#[test]
fn an_auto_pocket_feeds_faster_for_its_thin_bite_and_cuts_its_own_pass_depth() {
    let mut h = pocket_in(WALNUT);
    assert_eq!(
        h.form_value("clearing"),
        "auto",
        "a new pocket starts on Auto"
    );
    let auto = feed(&h);
    let auto_depth = h.form_value("tool")["pass_depth"].as_f64().unwrap();
    let diameter = h.form_value("tool")["diameter"].as_f64().unwrap();
    assert!(
        (auto_depth - diameter).abs() < 1e-6,
        "{auto_depth} {diameter}"
    );
    h.set_form_value("/clearing", "manual".into());
    h.frame(vec![]);
    assert!(auto > feed(&h), "{auto} {}", feed(&h));
    // back on Auto, back to its feed
    h.set_form_value("/clearing", "auto".into());
    h.frame(vec![]);
    assert!((feed(&h) - auto).abs() < 1e-6);
}

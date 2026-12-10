//! Edit ▸ Options ▸ Feeds and Speeds, and which material a toolpath's feeds are for.

use super::*;
use crate::app::options_apply::{Answer, Button};
use powerwhittle_tool_database::feeds_page::Spindle;

const MAPLE: &str = "Hard Maple";

/// Walnut's surface speed typed on the page, not applied yet.
fn type_walnut(h: &mut Harness, sfm: f64) {
    h.on_feeds_page(|page, _, _| {
        let mut all = page.library.materials.iter_mut();
        all.find(|m| m.name == "Walnut").unwrap().sfm = Some(sfm);
    });
}

#[test]
fn a_vector_on_a_layer_with_no_material_gets_job_setups_feeds() {
    let mut h = Harness::new();
    h.rectangle(0.0, 0.0, 20.0, 20.0);
    let id = *h.doc().vectors.keys().next_back().unwrap();
    h.select([id]);
    let feed = |h: &mut Harness| {
        h.invoke("pocket_toolpath");
        h.choose_tool("3 mm End Mill");
        h.form_value("tool")["feed_rate"].as_f64().unwrap()
    };
    // maple named in Job Setup only, then on the layer only: the same board, the same feeds
    h.given_document(|doc| doc.sheets[0].material = MAPLE.into());
    let inherited = feed(&mut h);
    h.given_document(|doc| {
        doc.sheets[0].material.clear();
        doc.layers[0].material = MAPLE.into();
    });
    let named = feed(&mut h);
    assert!((inherited - named).abs() < 1e-9, "{inherited} {named}");
    h.given_document(|doc| doc.layers[0].material.clear());
    let own = feed(&mut h);
    assert!((own - named).abs() > 1.0, "with none it is the bit's own");
}

#[test]
fn changes_wait_for_apply_and_cancel_throws_them_away() {
    let mut h = Harness::new();
    type_walnut(&mut h, 777.0);
    assert!(h.options_dirty());
    assert_eq!(h.kept_surface_speed("Walnut"), None, "nothing is kept yet");
    h.press_options_button(Button::Cancel);
    assert!(!h.options_window_open() && !h.options_dirty());
    h.on_feeds_page(|page, _, _| assert!(!page.dirty(), "opened afresh"));
    type_walnut(&mut h, 777.0);
    h.press_options_button(Button::Apply);
    assert_eq!(h.kept_surface_speed("Walnut"), Some(777.0));
    assert!(!h.options_dirty() && h.options_window_open());
    assert_eq!(h.status_message(), "Feeds and speeds saved");
}

#[test]
fn a_bits_chip_load_and_the_spindle_are_kept_with_the_bit_and_the_machine() {
    let mut h = Harness::new();
    h.given_machine();
    h.edit_machine(|m| m.spindle = [8000.0, 24000.0]);
    let spindle = Spindle {
        min_rpm: 8000.0,
        max_rpm: 18000.0,
        power_kw: 1.5,
        rated_rpm: 18000.0,
    };
    let bit = h.on_feeds_page(|page, tools, limits| {
        page.set_bit_chips(tools, [0.04, 0.0, 0.0]);
        page.set_spindle(limits, spindle);
        page.bit.clone()
    });
    h.press_options_button(Button::Apply);
    let kept = h.tool_database().get(&bit).unwrap();
    assert!((kept.chip_target - 0.04).abs() < 1e-12);
    let machine = h.machine().unwrap();
    assert!((machine.spindle[1] - 18000.0).abs() < 1e-9);
    assert!((machine.spindle_kw - 1.5).abs() < 1e-12);
}

#[test]
fn while_the_materials_library_is_open_changes_wait_and_are_not_lost() {
    let mut h = Harness::new();
    type_walnut(&mut h, 777.0);
    h.open_materials_library();
    h.press_options_button(Button::Apply);
    assert_eq!(h.kept_surface_speed("Walnut"), None);
    assert!(h.options_dirty(), "still waiting");
    assert!(
        h.status_message().contains("close the"),
        "{}",
        h.status_message()
    );
    h.answer_options(Answer::ApplyAndClose);
    assert!(h.options_window_open(), "not closed with changes lost");
}

#[test]
fn reset_puts_the_starter_numbers_back_once_applied() {
    let mut h = Harness::new();
    type_walnut(&mut h, 777.0);
    h.press_options_button(Button::Apply);
    h.on_feeds_page(|page, _, _| page.reset());
    h.press_options_button(Button::Apply);
    assert_eq!(h.kept_surface_speed("Walnut"), None);
}

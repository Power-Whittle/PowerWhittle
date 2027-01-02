//! The Web API's toolpath list checked as Save Toolpaths cuts (#1025): each toolpath after
//! the ones cut before it.

use super::Harness;
use super::web_api::{call, switched_on};
use serde_json::{Value, json};
use std::net::SocketAddr;

/// A 100 x 60 mm pocket `pocket` deep, then a V-carve of a 40 x 20 mm rectangle inside it
/// starting 6.35 mm down, on the pocket's floor, made as the buttons make them.
fn v_carved_into_a_pocket(pocket: f64) -> (Harness, SocketAddr) {
    use std::collections::BTreeSet;
    let (mut h, at) = switched_on();
    let vectors = |h: &Harness| h.app.doc.vectors.keys().copied().collect::<BTreeSet<_>>();
    h.rectangle(20.0, 20.0, 100.0, 60.0);
    let outline = vectors(&h);
    h.app.select(outline.iter().copied(), false);
    let mut settings = h.opening_settings("pocket_toolpath");
    settings["depth"] = pocket.into();
    h.run("pocket_toolpath", &settings).unwrap();
    h.rectangle(50.0, 40.0, 40.0, 20.0);
    let inner: Vec<_> = vectors(&h).difference(&outline).copied().collect();
    h.app.select(inner, false);
    let mut carve = h.opening_settings("vcarve_engrave_toolpath");
    carve["start_depth"] = 6.35.into();
    h.run("vcarve_engrave_toolpath", &carve).unwrap();
    (h, at)
}

/// Whether the toolpath list's row `row` warns that a bit's shank rubs.
fn shank_rubs(list: &Value, row: usize) -> bool {
    list["toolpaths"][row]["warnings"]
        .as_array()
        .unwrap_or_else(|| panic!("no row {row}: {list}"))
        .iter()
        .any(|w| w.as_str().unwrap().contains("shank rubs"))
}

/// The toolpath list checks each toolpath after the ones that cut before it, as Save
/// Toolpaths cuts them (#1025): a V-carve into a pocket's floor is not said to rub its shank
/// in the wood the pocket took out first.
#[test]
fn the_toolpath_list_checks_each_toolpath_after_the_ones_cut_before_it() {
    let (mut h, at) = v_carved_into_a_pocket(6.35);
    let (status, list) = call(&mut h, at, "GET", "toolpaths", None);
    assert_eq!(status, 200, "{list}");
    assert_eq!(list["toolpaths"].as_array().unwrap().len(), 2, "{list}");
    assert!(!shank_rubs(&list, 1), "the pocket cleared it first: {list}");
    // without the pocket the V-carve goes into uncut wood, and the list says so
    let first = *h.app.doc.toolpaths.keys().next().unwrap();
    h.app.doc.toolpaths.remove(&first);
    let (_, list) = call(&mut h, at, "GET", "toolpaths", None);
    assert!(shank_rubs(&list, 0), "{list}");
}

/// A pocket too shallow for the V-carve after it still leaves wood for the shank to rub,
/// and the list says so under the V-carve, not the pocket.
#[test]
fn the_toolpath_list_still_warns_of_wood_a_shallow_pocket_left() {
    let (mut h, at) = v_carved_into_a_pocket(2.0);
    let (status, list) = call(&mut h, at, "GET", "toolpaths", None);
    assert_eq!(status, 200, "{list}");
    assert!(shank_rubs(&list, 1), "{list}");
    assert!(!shank_rubs(&list, 0), "{list}");
}

/// A hidden toolpath is not saved, so it clears nothing for the shown ones: a shown V-carve
/// over a hidden pocket still warns of the wood it cuts into. The hidden pocket is checked
/// on its own.
#[test]
fn the_toolpath_list_leaves_hidden_toolpaths_out_of_the_cutting() {
    let (mut h, at) = v_carved_into_a_pocket(6.35);
    h.app.doc.toolpaths.values_mut().next().unwrap().visible = false;
    let (status, list) = call(&mut h, at, "GET", "toolpaths", None);
    assert_eq!(status, 200, "{list}");
    assert_eq!(list["toolpaths"][0]["visible"], false, "{list}");
    assert!(shank_rubs(&list, 1), "{list}");
}

/// With Group by bit the list checks the toolpaths in the order Save Toolpaths cuts them:
/// a pocket made after the V-carve into its floor, with the same bit as a pocket before it,
/// cuts before the V-carve.
#[test]
fn the_toolpath_list_checks_in_the_order_group_by_bit_cuts() {
    use std::collections::BTreeSet;
    let (mut h, at) = switched_on();
    let vectors = |h: &Harness| h.app.doc.vectors.keys().copied().collect::<BTreeSet<_>>();
    let mut pocket = h.opening_settings("pocket_toolpath");
    pocket["depth"] = 6.35.into();
    // a small pocket off to the side first, with the end mill
    h.rectangle(150.0, 20.0, 20.0, 20.0);
    let aside = vectors(&h);
    h.app.select(aside.iter().copied(), false);
    h.run("pocket_toolpath", &pocket).unwrap();
    // the V-carve, starting on the floor of a pocket not made yet
    h.rectangle(50.0, 40.0, 40.0, 20.0);
    let inner: Vec<_> = vectors(&h).difference(&aside).copied().collect();
    h.app.select(inner.iter().copied(), false);
    let mut carve = h.opening_settings("vcarve_engrave_toolpath");
    carve["start_depth"] = 6.35.into();
    h.run("vcarve_engrave_toolpath", &carve).unwrap();
    // the pocket round it, with the end mill again
    let before = vectors(&h);
    h.rectangle(20.0, 20.0, 100.0, 60.0);
    let outline: Vec<_> = vectors(&h).difference(&before).copied().collect();
    h.app.select(outline, false);
    h.run("pocket_toolpath", &pocket).unwrap();
    h.given_machine();
    // in list order the V-carve cuts before the pocket round it
    h.edit_machine(|m| m.group_by_bit = false);
    let (status, list) = call(&mut h, at, "GET", "toolpaths", None);
    assert_eq!(status, 200, "{list}");
    assert!(shank_rubs(&list, 1), "{list}");
    // grouped by bit, both pockets cut first
    h.edit_machine(|m| m.group_by_bit = true);
    let (_, list) = call(&mut h, at, "GET", "toolpaths", None);
    assert!(!shank_rubs(&list, 1), "{list}");
}

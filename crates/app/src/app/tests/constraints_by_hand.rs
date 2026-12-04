//! Constraints put on by hand: the right-click menu's Constraints submenu and the 2D view's
//! Constraints drop-down.

use super::*;
use powerwhittle_core::geometry::Path;

fn lines(h: &mut Harness, paths: Vec<Path>) -> Vec<EntityId> {
    let mut c = Change::builder(h.doc());
    let ids = paths.into_iter().map(|p| c.add(p)).collect();
    h.given(&c.finish());
    ids
}

fn names(items: &[gui::MenuItem]) -> Vec<String> {
    items.iter().map(|i| i.name.clone()).collect()
}

fn item<'a>(items: &'a [gui::MenuItem], name: &str) -> &'a gui::MenuItem {
    items.iter().find(|i| i.name == name).unwrap()
}

#[test]
fn the_right_click_menu_offers_only_the_rules_that_fit_and_one_undo_takes_one_back() {
    let mut h = Harness::new();
    let [l] = lines(
        &mut h,
        vec![Path::polyline(
            &[Point::new(0.0, 0.0), Point::new(10.0, 3.0)],
            false,
        )],
    )[..] else {
        panic!()
    };
    h.select([l]);
    let menu = h.selection_menu_at(Some(Point::new(5.0, 1.5)));
    let rules = &item(&menu, "Constraints").children;
    assert_eq!(names(rules), ["Horizontal", "Vertical", "Fixed"]);
    let horizontal = item(rules, "Horizontal").action.clone();
    assert!(h.available(&horizontal));
    h.invoke(&horizontal);
    assert_eq!(
        h.doc().vectors[&l].segments[0].end(),
        Point::new(10.0, 0.0),
        "levelled"
    );
    assert_eq!(h.doc().constraints.len(), 1);
    assert!(
        h.status_message().contains("Horizontal"),
        "{}",
        h.status_message()
    );
    h.undo();
    assert_eq!(h.doc().constraints.len(), 0);
    assert_eq!(h.doc().vectors[&l].segments[0].end(), Point::new(10.0, 3.0));
}

#[test]
fn a_rule_that_would_clash_is_greyed_with_the_reason_and_never_added() {
    let mut h = Harness::new();
    let [l] = lines(
        &mut h,
        vec![Path::polyline(
            &[Point::new(0.0, 0.0), Point::new(10.0, 3.0)],
            false,
        )],
    )[..] else {
        panic!()
    };
    h.select([l]);
    let horizontal = item(&h.rule_dropdown(), "Horizontal").action.clone();
    h.invoke(&horizontal);
    let vertical = item(&h.rule_dropdown(), "Vertical").action.clone();
    assert!(!h.available(&vertical), "first come, first stay");
    let why = h.unavailable_why(&vertical);
    assert!(why.contains("horizontal"), "{why}");
    h.invoke(&vertical);
    assert_eq!(h.doc().constraints.len(), 1, "never added");
}

#[test]
fn the_drop_down_lists_all_six_and_says_what_to_select_for_those_that_do_not_fit() {
    let h = Harness::new();
    let rules = h.rule_dropdown();
    assert_eq!(
        names(&rules),
        [
            "Horizontal",
            "Vertical",
            "Parallel",
            "Equal",
            "Concentric",
            "Fixed"
        ]
    );
    for rule in &rules {
        assert!(!h.available(&rule.action), "{}", rule.name);
        let why = h.unavailable_why(&rule.action);
        assert!(why.starts_with("Select"), "{}: {why}", rule.name);
    }
}

#[test]
fn with_two_lines_the_one_picked_last_stays_still_and_choose_changes_it() {
    let mut h = Harness::new();
    let ids = lines(
        &mut h,
        vec![
            Path::polyline(&[Point::new(0.0, 0.0), Point::new(10.0, 0.0)], false),
            Path::polyline(&[Point::new(0.0, 20.0), Point::new(10.0, 25.0)], false),
        ],
    );
    let [flat, slanted] = ids[..] else { panic!() };
    // picked last: the flat line stays, the slanted one turns to match it
    h.select([slanted, flat]);
    assert_eq!(h.rule_references(), [flat], "shown magenta");
    let parallel = item(&h.rule_dropdown(), "Parallel").action.clone();
    h.invoke(&parallel);
    let end = h.doc().vectors[&slanted].segments[0].end();
    assert!((end.y - 20.0).abs() < 1e-6, "turned level: {end:?}");
    assert_eq!(
        h.doc().vectors[&flat].segments[0].end(),
        Point::new(10.0, 0.0)
    );
    h.undo();
    // Choose makes the slanted line the one that stays still
    h.select([slanted, flat]);
    h.invoke(gui::CHOOSE_RULE_REFERENCE);
    h.frame(vec![]);
    h.click(h.at(5.0, 22.5), Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(h.rule_references(), [slanted], "chosen");
    let parallel = item(&h.rule_dropdown(), "Parallel").action.clone();
    h.invoke(&parallel);
    let end = h.doc().vectors[&flat].segments[0].end();
    assert!(
        (end.y / end.x - 0.5).abs() < 1e-6,
        "the flat line turned: {end:?}"
    );
}

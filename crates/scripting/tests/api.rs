//! What a gadget can ask and set beyond running commands: which ids a command made, what an
//! item is, and what is selected.

use cmd_draw_circle::DrawCircle;
use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::testing::{sample_document, square, two_components};
use powerwhittle_core::{Change, Registry};
use powerwhittle_scripting::{Limits, ScriptError, run_gadget};
use serde_json::json;

fn registry() -> Registry {
    let mut r = Registry::default();
    r.add::<DrawCircle>();
    r
}

fn run_on(doc: &Document, source: &str) -> Result<Change, ScriptError> {
    run_gadget(
        "test.lua",
        source,
        doc,
        &registry(),
        &json!({}),
        Limits::default(),
    )
}

/// A job with one square written as text (id 1) and one plain square (id 2).
fn text_and_square() -> Document {
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    let letter = c.add(square(0.0, 0.0, 10.0));
    let group = doc.next_group();
    c.set_group(letter, Some(group));
    c.set_text(group, Some(json!({ "text": "I" })));
    c.add(square(20.0, 0.0, 5.0));
    doc.apply(&c.finish()).unwrap();
    doc
}

#[test]
fn a_command_gives_back_the_ids_it_made() {
    let change = run_on(
        &sample_document(),
        r#"
        function run()
          local made = cutcraft.run("draw_circle", { center = { x = 10, y = 20 }, radius = 5 })
          if #made ~= 1 then error("made " .. #made) end
          local again = cutcraft.run("draw_circle", { center = { x = 40, y = 20 }, radius = 5 })
          if again[1] <= made[1] then error("not a new id") end
          cutcraft.message(tostring(made[1]))
        end
    "#,
    )
    .unwrap();
    let mut doc = sample_document();
    doc.apply(&change).unwrap();
    let id: u64 = change.notes[0].parse().unwrap();
    assert!(doc.vectors.contains_key(&EntityId(id)), "{id}");
}

#[test]
fn a_gadget_picks_what_the_next_command_works_on() {
    let doc = sample_document();
    let first = doc.selection.iter().next().copied().unwrap();
    let change = run_on(
        &doc,
        &format!(
            r#"
        function run()
          cutcraft.select({{ {} }})
          local now = cutcraft.selection()
          if #now ~= 1 or now[1] ~= {} then error("not picked") end
        end
    "#,
            first.0, first.0
        ),
    )
    .unwrap();
    let mut after = doc.clone();
    after.apply(&change).unwrap();
    assert_eq!(after.selection.iter().copied().collect::<Vec<_>>(), [first]);
    // and undoing the run picks what was picked before
    after.apply(&change.inverse()).unwrap();
    assert_eq!(after.selection, doc.selection);
}

#[test]
fn selecting_nothing_clears_the_selection() {
    let change = run_on(
        &sample_document(),
        r#"function run() cutcraft.select({}) if #cutcraft.selection() ~= 0 then error("still picked") end end"#,
    )
    .unwrap();
    let mut after = sample_document();
    after.apply(&change).unwrap();
    assert!(after.selection.is_empty());
}

#[test]
fn selecting_an_id_that_is_not_there_names_it() {
    let err = run_on(
        &sample_document(),
        "function run()\n  cutcraft.select({ 9999 })\nend",
    )
    .unwrap_err();
    let why = err.to_string();
    assert!(why.contains("9999"), "{why}");
    assert!(why.contains("test.lua:2"), "names the gadget's line: {why}");
}

#[test]
fn a_gadget_can_pick_components_too() {
    let doc = two_components();
    let change = run_on(
        &doc,
        r#"
        function run()
          cutcraft.select({ 1, 2 })
          local k = cutcraft.item(2)
          if k.kind ~= "component" then error(k.kind) end
        end
    "#,
    );
    assert!(change.is_ok(), "{change:?}");
}

#[test]
fn an_item_says_whether_it_is_text_a_vector_or_nothing() {
    let change = run_on(
        &text_and_square(),
        r#"
        function run()
          local letter, plain = cutcraft.item(1), cutcraft.item(2)
          local b = plain.bounds
          cutcraft.message(letter.kind .. " " .. plain.kind .. " " .. tostring(plain.closed)
            .. string.format(" %g %g %g %g", b.min.x, b.min.y, b.max.x, b.max.y)
            .. " " .. tostring(cutcraft.item(77)))
        end
    "#,
    )
    .unwrap();
    assert_eq!(change.notes, ["text vector true 20 0 25 5 nil"]);
}

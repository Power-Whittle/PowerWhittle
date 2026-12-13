//! Settings a toolpath's schema describes for the Web API but sets in a window of its own.

use super::*;

#[test]
fn a_setting_marked_off_the_form_is_not_drawn_on_it() {
    // #1013: Edit Tabs' settings are in the schema, so the Web API can name them
    let schema = serde_json::json!({
        "type": "object",
        "properties": {
            "tabs": { "type": "boolean" },
            "tab": { "type": "object", "x-form": false,
                     "properties": { "length": { "type": "number" } } }
        }
    });
    let f = fields(&schema);
    assert!(f.iter().any(|f| f.key == "tabs"));
    assert!(f.iter().all(|f| f.key != "tab"), "set in its own window");
}

#[test]
fn the_profile_form_still_leaves_the_tab_settings_to_edit_tabs() {
    let schema = registry().get("profile_toolpath").unwrap().schema();
    let f = fields(&schema);
    assert!(f.iter().all(|f| f.key != "tab" && f.key != "tab_points"));
}

use super::*;
use serde_json::json;

/// A `templates` folder of its own for one test.
fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pw-form-sets-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn pocket() -> Value {
    json!({ "depth": 6.0, "allowance": 0.0, "name": "Pocket 1" })
}

#[test]
fn a_saved_set_comes_back_in_the_drop_down_and_fills_the_form_but_not_its_name() {
    let t = folder("save");
    let mut deep = pocket();
    deep["depth"] = 12.0.into();
    deep["name"] = "Sign pocket".into();
    save(&t, "pocket_toolpath", "Pocket", "Deep hardwood", &deep).unwrap();
    let sets = list(&t, "pocket_toolpath");
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0].name, "Deep hardwood");
    assert_eq!(
        list(&t, "profile_toolpath"),
        [],
        "another form's are its own"
    );
    let mut form = pocket();
    load(&sets[0], "pocket_toolpath", "Pocket", &mut form).unwrap();
    assert_eq!(form["depth"], 12.0);
    assert_eq!(form["name"], "Pocket 1", "the toolpath keeps its own name");
}

#[test]
fn a_set_can_be_renamed_and_deleted() {
    let t = folder("rename");
    let saved = save(&t, "pocket_toolpath", "Pocket", "One", &pocket()).unwrap();
    save(&t, "pocket_toolpath", "Pocket", "Two", &pocket()).unwrap();
    assert!(rename(&saved, "Two").is_err(), "not over another");
    let renamed = rename(&saved, "Shallow").unwrap();
    let names: Vec<String> = list(&t, "pocket_toolpath")
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["Shallow", "Two"]);
    delete(&renamed).unwrap();
    assert_eq!(list(&t, "pocket_toolpath").len(), 1);
}

#[test]
fn a_name_a_folder_would_take_apart_is_refused() {
    for bad in ["", "  ", "a/b", "..", ".hidden", "x:y"] {
        assert!(!usable_name(bad), "{bad:?}");
    }
    assert!(!usable_name("Deep hardwood (1/4 in)"));
    assert!(usable_name("Deep hardwood, 6 mm"));
}

#[test]
fn a_new_form_opens_with_the_users_default() {
    let t = folder("default");
    let built_in = pocket();
    assert_eq!(
        opened_with(&t, "pocket_toolpath", "Pocket", &built_in),
        built_in
    );
    let mut mine = pocket();
    mine["allowance"] = 0.2.into();
    mine["name"] = "Mine".into();
    set_default(&t, "pocket_toolpath", "Pocket", &mine).unwrap();
    assert!(has_default(&t, "pocket_toolpath"));
    let opened = opened_with(&t, "pocket_toolpath", "Pocket", &built_in);
    assert_eq!(opened["allowance"], 0.2);
    assert_eq!(
        opened["name"], "Pocket 1",
        "a default never names the toolpath"
    );
}

#[test]
fn settings_saved_with_the_old_button_show_in_their_forms_drop_down() {
    let t = folder("older");
    let bytes = form_settings("pocket_toolpath", "Pocket", &pocket());
    std::fs::write(t.join("My pocket.ccsettings"), bytes).unwrap();
    std::fs::write(t.join("job.cctemplate"), b"{}").unwrap();
    let other = form_settings("profile_toolpath", "Profile", &json!({}));
    std::fs::write(t.join("My profile.ccsettings"), other).unwrap();
    let names: Vec<String> = list(&t, "pocket_toolpath")
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["My pocket"]);
}

#[test]
fn the_forms_with_saved_settings_are_found_in_one_look() {
    let t = folder("saved-forms");
    assert!(saved_forms(&t).is_empty(), "none yet");
    save(
        &t,
        "draw_star",
        "Draw Star",
        "Five",
        &json!({ "points": 5 }),
    )
    .unwrap();
    set_default(&t, "rotate", "Rotate", &json!({ "angle": 90.0 })).unwrap();
    // one saved with the old Save Settings… straight into templates
    std::fs::write(
        t.join(format!("old.{FORM_SETTINGS_EXTENSION}")),
        form_settings("mirror", "Mirror", &json!({})),
    )
    .unwrap();
    // an emptied folder is no saved settings
    std::fs::create_dir_all(t.join("form-settings").join("draw_circle")).unwrap();
    let found: Vec<String> = saved_forms(&t).into_iter().collect();
    assert_eq!(found, ["draw_star", "mirror", "rotate"]);
}

//! A module read from its folder and run through its program, as the app does it.

use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_core::{CommandError, DynCommand, Form};
use powerwhittle_modules::ai::{AiShare, AiState};
use powerwhittle_modules::{ModuleTool, PageKind, read};
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

const MODULE: &str = r#"
protocol = 1

[[tool]]
id = "frame"
name = "Frame Selection"
tooltip = "Draws a rectangle around the selected vectors"
page = "design"
group = "Create Vectors"
after = "draw_star"
icon = "frame.png"
form = "create"
settings = "frame.schema.json"
shortcut = "Ctrl+Shift+F"

[[tool]]
id = "no_key"
name = "Needs a Key"
tooltip = "Draws a frame once the module's key is set"
page = "design"
group = "Create Vectors"
form = "apply"

[[tool]]
id = "crash"
name = "Crash"
tooltip = "Fails every time it is run"
page = "toolpaths"
group = "Toolpath Operations"
form = "create"

[[tool]]
id = "slow"
name = "Slow"
tooltip = "Takes far too long every time"
page = "design"
group = "Create Vectors"
form = "create"

[[tool]]
id = "picture"
name = "Picture"
tooltip = "Frames the selection after asking Google AI for two pictures"
page = "design"
group = "Create Vectors"
form = "create"

[[tool]]
id = "picture_fails"
name = "Picture Fails"
tooltip = "Asks Google AI for a picture, then makes nothing of it"
page = "design"
group = "Create Vectors"
form = "create"

[[setting]]
key = "api_key"
name = "API key"
secret = true
"#;

const SCHEMA: &str = r#"{
  "type": "object",
  "properties": {
    "gap": { "type": "number", "title": "Gap", "description": "How far out the frame is", "default": 2.0,
             "x-diagram": "pictures/gap.svg", "x-dim": "G" }
  }
}"#;

/// A module folder like one installed from the Add-ons window, with the test program as its program.
fn installed(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pw-module-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("module.toml"), MODULE).unwrap();
    std::fs::write(dir.join("frame.schema.json"), SCHEMA).unwrap();
    std::fs::copy(
        env!("CARGO_BIN_EXE_module-test-program"),
        dir.join(format!("program{}", std::env::consts::EXE_SUFFIX)),
    )
    .unwrap();
    dir
}

fn tool<'a>(tools: &'a [ModuleTool], id: &str) -> &'a ModuleTool {
    tools.iter().find(|t| t.id() == id).unwrap()
}

/// A job with a 10 × 20 mm rectangle at (0, 0), selected.
fn job_with_a_box() -> Document {
    let mut doc = Document::default();
    let corners = [
        Point::new(0.0, 0.0),
        Point::new(10.0, 0.0),
        Point::new(10.0, 20.0),
        Point::new(0.0, 20.0),
    ];
    doc.vectors
        .insert(EntityId(1), Path::polyline(&corners, true));
    doc.selection = [EntityId(1)].into_iter().collect();
    doc
}

#[test]
fn a_modules_tools_read_like_built_in_ones_and_say_where_they_go() {
    let dir = installed("read");
    let (module, tools, placements) = read("frames", "Frames", &dir, Some("program")).unwrap();
    assert_eq!(module.file.settings[0].key, "api_key");
    let frame = tool(&tools, "module_frames_frame");
    let meta = frame.meta();
    assert_eq!(meta.label, "Frame Selection");
    assert_eq!(meta.group, "Create Vectors");
    assert_eq!(meta.icon, "modules/frames/frame.png");
    assert_eq!(meta.form, Form::Create);
    assert_eq!(frame.default_params(), json!({ "gap": 2.0 }));
    assert_eq!(frame.schema()["properties"]["gap"]["title"], "Gap");
    assert_eq!(
        frame.schema()["properties"]["gap"]["x-diagram"],
        "modules/frames/pictures/gap.svg",
        "its measurements picture is found among the module's own"
    );
    assert_eq!(meta.shortcut, "Ctrl+Shift+F");
    assert_eq!(
        tool(&tools, "module_frames_no_key").meta().form,
        Form::Apply
    );
    let first = &placements[0];
    assert_eq!(first.command, "module_frames_frame");
    assert_eq!(first.page, PageKind::Design);
    assert_eq!(first.after.as_deref(), Some("draw_star"));
    assert_eq!(
        first.icon,
        Some(("modules/frames/frame.png".into(), dir.join("frame.png")))
    );
    assert_eq!(placements[2].page, PageKind::Toolpaths);
    let frame = tools.into_iter().next().unwrap().without_shortcut();
    assert_eq!(
        frame.meta().shortcut,
        "",
        "taken away when another action has it"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_create_tool_adds_what_its_program_made_and_selects_it() {
    let dir = installed("create");
    let (_, tools, _) = read("frames", "Frames", &dir, Some("program")).unwrap();
    let doc = job_with_a_box();
    let change = tool(&tools, "module_frames_frame")
        .run_json(&doc, &json!({ "gap": 2.0 }))
        .unwrap();
    let made: Vec<&Path> = change.added().collect();
    assert_eq!(made.len(), 1);
    let bounds = made[0].bounds();
    assert_eq!((bounds.min.x, bounds.min.y), (-2.0, -2.0));
    assert_eq!((bounds.max.x, bounds.max.y), (12.0, 22.0));
    let mut after = doc.clone();
    let mut history = powerwhittle_core::History::default();
    history.apply(&mut after, change).unwrap();
    assert_eq!(after.vectors.len(), 2, "the box stays");
    assert_eq!(after.selection.len(), 1, "the frame is selected");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_modules_own_settings_reach_its_program_and_its_words_reach_the_user() {
    let dir = installed("settings");
    let (module, tools, _) = read("frames", "Frames", &dir, Some("program")).unwrap();
    let needs_key = tool(&tools, "module_frames_no_key");
    let doc = job_with_a_box();
    let refused = needs_key.run_json(&doc, &json!({})).unwrap_err();
    assert_eq!(
        refused,
        CommandError::Failed("Set your API key in Settings ▸ Modules first.".into())
    );
    module
        .settings
        .write()
        .unwrap()
        .insert("api_key".into(), json!("abc"));
    let change = needs_key.run_json(&doc, &json!({})).unwrap();
    let mut after = doc.clone();
    powerwhittle_core::History::default()
        .apply(&mut after, change)
        .unwrap();
    assert_eq!(
        after.vectors.len(),
        1,
        "Apply: the frame takes the box's place"
    );
    assert!(!after.vectors.contains_key(&EntityId(1)));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn an_apply_tool_with_nothing_selected_asks_for_a_selection_without_running() {
    let dir = installed("nothing");
    let (_, tools, _) = read("frames", "Frames", &dir, Some("program")).unwrap();
    let refused = tool(&tools, "module_frames_no_key")
        .run_json(&Document::default(), &json!({}))
        .unwrap_err();
    assert_eq!(refused, CommandError::NothingSelected);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_program_that_fails_or_hangs_is_reported_and_powerwhittle_carries_on() {
    let dir = installed("fails");
    let (_, tools, _) = read("frames", "Frames", &dir, Some("program")).unwrap();
    let doc = job_with_a_box();
    let CommandError::Failed(why) = tool(&tools, "module_frames_crash")
        .run_json(&doc, &json!({}))
        .unwrap_err()
    else {
        panic!("a failure");
    };
    assert_eq!(why, "The Frames module failed: the picture service is down");
    let (_, tools, _) = read("frames", "Frames", &dir, Some("program")).unwrap();
    let slow = tools
        .into_iter()
        .find(|t| t.id() == "module_frames_slow")
        .unwrap()
        .with_time_limit(Duration::from_millis(300));
    let CommandError::Failed(why) = slow.run_json(&doc, &json!({})).unwrap_err() else {
        panic!("stopped");
    };
    assert!(why.contains("was stopped"), "{why}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_broken_module_says_what_is_wrong_in_the_users_words() {
    let dir = installed("broken");
    let no_program = read("frames", "Frames", &dir, None).err().unwrap();
    assert!(no_program.contains("no program"), "{no_program}");
    std::fs::write(dir.join("frame.schema.json"), "[1, 2]").unwrap();
    let bad_schema = read("frames", "Frames", &dir, Some("program"))
        .err()
        .unwrap();
    assert!(bad_schema.contains("Frame Selection"), "{bad_schema}");
    std::fs::remove_file(dir.join("module.toml")).unwrap();
    let missing = read("frames", "Frames", &dir, Some("program"))
        .err()
        .unwrap();
    assert!(
        missing.starts_with("The Frames module has no module.toml"),
        "{missing}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Module `dir`'s tool `id`, read afresh.
fn taken(dir: &std::path::Path, id: &str) -> ModuleTool {
    let (_, tools, _) = read("frames", "Frames", dir, Some("program")).unwrap();
    tools.into_iter().find(|t| t.id() == id).unwrap()
}

#[test]
fn a_module_that_uses_the_google_key_is_handed_it_and_counted_against_the_day() {
    let dir = installed("google");
    let doc = job_with_a_box();
    let failed = |tool: &ModuleTool| match tool.run_json(&doc, &json!({})).unwrap_err() {
        CommandError::Failed(why) => why,
        other => panic!("{other:?}"),
    };
    // a module that doesn't ask for the key is never handed it
    assert_eq!(
        failed(&taken(&dir, "module_frames_picture")),
        "No Google AI key was handed over."
    );
    std::fs::write(
        dir.join("module.toml"),
        MODULE.replacen(
            "protocol = 1",
            "protocol = 1\nuses = [\"google_ai_key\"]",
            1,
        ),
    )
    .unwrap();
    let ai = AiShare::default();
    let picture = taken(&dir, "module_frames_picture").with_ai(ai.clone());
    let fails = taken(&dir, "module_frames_picture_fails").with_ai(ai.clone());
    *ai.write().unwrap() = AiState {
        key: None,
        pictures_left: Some(3),
        pictures_made: 0,
    };
    let no_key = failed(&picture);
    assert!(
        no_key.contains("Edit ▸ Options ▸ Google AI") && no_key.contains("Frames"),
        "{no_key}"
    );
    ai.write().unwrap().key = Some("abc".into());
    let change = picture.run_json(&doc, &json!({})).unwrap();
    assert_eq!(change.added().count(), 1);
    assert_eq!(ai.read().unwrap().pictures_left, Some(1));
    assert_eq!(
        failed(&fails),
        "Google drew nothing usable; try other words.",
        "its own words"
    );
    let state = ai.read().unwrap().clone();
    assert_eq!(
        (state.pictures_left, state.pictures_made),
        (Some(0), 3),
        "what it asked for is counted though it made nothing"
    );
    let limit = failed(&picture);
    assert!(limit.contains("limit"), "{limit}");
    assert_eq!(ai.read().unwrap().pictures_made, 3, "not run at all");
    ai.write().unwrap().pictures_left = None;
    picture.run_json(&doc, &json!({})).unwrap();
    assert_eq!(
        ai.write().unwrap().take_made(),
        5,
        "no limit: still counted"
    );
    let _ = std::fs::remove_dir_all(dir);
}

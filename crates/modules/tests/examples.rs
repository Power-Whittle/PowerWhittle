//! The example modules in `examples/` (docs/modules.md): the same tool written as a plain Lua
//! script and as a Rust program, read and run the way the app does, making the same frame.

use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_core::{CommandError, DynCommand};
use powerwhittle_modules::read;
use serde_json::json;
use std::path::PathBuf;

fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name)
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

/// The frame tool `module` brings, run on the box with a 2 mm gap: the corners it drew.
fn framed(module: &str, folder: &std::path::Path, program: Option<&str>) -> (f64, f64, f64, f64) {
    let (_, tools, placements) = read(module, "Frame", folder, program).unwrap();
    assert_eq!(placements[0].group, "Create Vectors");
    let frame = &tools[0];
    assert_eq!(frame.default_params(), json!({ "gap": 5.0 }));
    assert_eq!(
        frame.schema()["properties"]["gap"]["x-diagram"],
        format!("modules/{module}/pictures/gap.svg")
    );
    let change = frame
        .run_json(&job_with_a_box(), &json!({ "gap": 2.0 }))
        .unwrap();
    let made: Vec<&Path> = change.added().collect();
    assert_eq!(made.len(), 1);
    let b = made[0].bounds();
    assert_eq!(
        frame.run_json(&Document::default(), &json!({ "gap": 2.0 })),
        Err(CommandError::Failed(
            "Select the vectors to frame first.".into()
        )),
        "its own words when nothing is selected"
    );
    (b.min.x, b.min.y, b.max.x, b.max.y)
}

#[test]
fn the_lua_example_frames_the_selection() {
    let corners = framed("frame-lua", &example("frame-lua"), None);
    assert_eq!(corners, (-2.0, -2.0, 12.0, 22.0));
}

#[test]
fn the_rust_example_frames_the_selection_the_same() {
    // installed as the Add-ons window would: its files, and its program built for this system
    let dir = std::env::temp_dir().join(format!("pw-example-rust-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let source = example("frame-rust");
    for file in ["addon.toml", "module.toml", "frame.schema.json"] {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(source.join(file), dir.join(file)).unwrap();
    }
    std::fs::copy(
        env!("CARGO_BIN_EXE_frame-module"),
        dir.join(format!("frame-module{}", std::env::consts::EXE_SUFFIX)),
    )
    .unwrap();
    let corners = framed("frame-rust", &dir, Some("frame-module"));
    assert_eq!(corners, (-2.0, -2.0, 12.0, 22.0));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn both_examples_bring_the_same_files_but_their_code() {
    let files = |name: &str| -> Vec<String> {
        let root = example(name);
        let mut found = Vec::new();
        let mut pending = vec![root.clone()];
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    found.push(
                        path.strip_prefix(&root)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        let code = |f: &String| {
            std::path::Path::new(f)
                .extension()
                .is_some_and(|e| e == "lua" || e == "rs")
        };
        found.retain(|f| !code(f));
        found.sort();
        found
    };
    assert_eq!(files("frame-lua"), files("frame-rust"));
}

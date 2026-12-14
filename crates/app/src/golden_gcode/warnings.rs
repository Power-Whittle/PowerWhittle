//! The warnings part: a job that is wrong on purpose, one mistake for each of the checks
//! before cutting, run against a small hobby machine. What the checks find is kept in
//! `tests/golden/standard-warnings.txt` (check, how serious, which toolpath), so a change that
//! stops a check firing, or makes it fire where it should not, fails here.
//! `GOLDEN_GCODE_UPDATE=1` writes the file again; read the difference before committing.

use super::standard::{Builder, rect};
use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_core::preflight::{Limits, check};
use serde_json::json;

/// A small hobby machine: 250 × 250 mm bed, 15 mm of Z travel, 5 m/min at most, a
/// 10,000–24,000 rpm spindle.
fn machine() -> Limits {
    Limits {
        name: "Test machine".into(),
        bed: [250.0, 250.0],
        z_travel: 15.0,
        max_rate: [5000.0, 5000.0, 1000.0],
        spindle: [10_000.0, 24_000.0],
        ..Limits::default()
    }
}

/// One mistake for each check, each its own toolpath named for what is wrong with it.
fn wrong_job() -> Builder {
    let mut b = Builder::new();
    let small = json!({"name": "3 mm End Mill", "diameter": 3.0, "pass_depth": 1.5,
                       "stepover": 0.4, "flute_length": 8.0, "shank_diameter": 6.0});

    let loose = b.shape(rect(10.0, 10.0, 60.0, 60.0));
    b.toolpath(
        "profile_toolpath",
        &[loose],
        json!({"name": "Cut free with no tabs", "depth": 20.0, "through": true, "tabs": "none"}),
    );
    let spoil = b.shape(rect(80.0, 10.0, 120.0, 60.0));
    b.toolpath(
        "profile_toolpath",
        &[spoil],
        json!({"name": "Into the spoilboard", "depth": 26.0, "tabs": "flat"}),
    );
    let deep = b.shape(rect(140.0, 10.0, 180.0, 60.0));
    b.toolpath(
        "pocket_toolpath",
        &[deep],
        json!({"name": "Deeper than the flutes reach", "depth": 14.0, "tool": small}),
    );
    let fast = b.shape(Path::circle(Point::new(35.0, 100.0), 15.0));
    b.toolpath(
        "pocket_toolpath",
        &[fast],
        json!({"name": "Faster than the machine", "depth": 2.0,
               "tool": {"feed_rate": 9000.0, "plunge_rate": 3000.0, "spindle_speed": 30000.0}}),
    );
    let off_bed = b.shape(rect(260.0, 10.0, 290.0, 60.0));
    b.toolpath(
        "pocket_toolpath",
        &[off_bed],
        json!({"name": "Off the bed", "depth": 3.0}),
    );
    let clamped = b.shape(rect(200.0, 130.0, 250.0, 180.0));
    b.toolpath(
        "pocket_toolpath",
        &[clamped],
        json!({"name": "Under a clamp", "depth": 3.0}),
    );
    let reach = b.shape(rect(10.0, 130.0, 50.0, 170.0));
    b.toolpath(
        "pocket_toolpath",
        &[reach],
        json!({"name": "Past the end of the flutes", "depth": 12.0,
               "tool": {"name": "3 mm Straight", "diameter": 3.0, "pass_depth": 12.0,
                        "flute_length": 8.0, "shank_diameter": 3.0}}),
    );
    let sideways = b.shape(rect(70.0, 130.0, 110.0, 170.0));
    b.toolpath(
        "profile_toolpath",
        &[sideways],
        json!({"name": "A drill moved sideways", "depth": 3.0,
               "tool": {"name": "6 mm Drill", "drill_only": true}}),
    );
    let twice = b.shape(rect(130.0, 130.0, 170.0, 170.0));
    b.toolpath(
        "pocket_toolpath",
        &[twice],
        json!({"name": "First pass", "depth": 4.0}),
    );
    b.toolpath(
        "pocket_toolpath",
        &[twice],
        json!({"name": "Cuts only air", "depth": 4.0}),
    );
    // the clamp is put down after the toolpath was made, as when a job is set up again
    b.doc
        .keep_out
        .push(powerwhittle_core::keep_out::KeepOutZone {
            name: "Clamp".into(),
            path: rect(220.0, 150.0, 270.0, 200.0),
            stands: 20.0,
        });
    b
}

/// What the checks find on the wrong job, one line each, sorted: check, how serious, toolpath.
fn findings() -> String {
    let b = wrong_job();
    assert!(b.problems.is_empty(), "{:#?}", b.problems);
    let doc = &b.doc;
    let toolpaths: Vec<_> = doc.toolpaths.values().collect();
    let mut lines: Vec<String> = check(doc, &toolpaths, &machine())
        .iter()
        .map(|f| {
            let on = f
                .toolpath
                .and_then(|id| doc.toolpaths.get(&id))
                .map_or("the job", |t| t.name.as_str());
            format!("{:?}, {:?}: {on}", f.check, f.severity)
        })
        .collect();
    lines.sort();
    lines.dedup();
    lines.join("\n") + "\n"
}

#[test]
fn the_checks_before_cutting_still_catch_each_mistake() {
    let path = super::golden_dir().join("standard-warnings.txt");
    let today = findings();
    if std::env::var_os("GOLDEN_GCODE_UPDATE").is_some() {
        std::fs::write(&path, &today).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        expected.replace("\r\n", "\n"),
        today,
        "What the checks before cutting find on the wrong job has changed (left: on file, \
         right: today). If the change is meant, write the file again with \
         GOLDEN_GCODE_UPDATE=1 (tests/golden/README.md)."
    );
}

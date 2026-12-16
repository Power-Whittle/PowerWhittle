#[test]
fn every_old_rotary_name_is_renamed_to_a_post_cut_craft_has() {
    use super::*;
    let names: Vec<String> = BUILT_IN
        .iter()
        .map(|(_, text)| Post::parse(text).unwrap().name)
        .collect();
    let mut renamed_count = 0;
    for controller in ["GRBL", "Mach3", "FluidNC ATC"] {
        for wrapped in ["Y", "X"] {
            for g93 in ["", " G93"] {
                for units in ["mm", "inch"] {
                    let ext = if controller == "Mach3" { "tap" } else { "nc" };
                    let old = format!(
                        "Cut Craft {controller} Wrap {wrapped} to A{g93} ({units}) (*.{ext})"
                    );
                    let new = renamed(&old).unwrap();
                    assert!(names.contains(&new), "{old} -> {new}");
                    renamed_count += 1;
                }
            }
        }
    }
    assert_eq!(renamed_count, 24);
    let new = renamed("Cut Craft FluidNC ATC Wrap A G93 (mm) (*.nc)").unwrap();
    assert!(names.contains(&new), "{new}");
    for kept in [
        "My Wrap Y to A (mm)",
        "Cut Craft GRBL Wrap Y to Anything",
        "Cut Craft GRBL Wrap Y to A (mm) (*.nc) - Custom",
        "Cut Craft GRBL Wrap Y to A (mm) (*.tap)",
    ] {
        assert_eq!(renamed(kept), None, "{kept}");
    }
}

use super::*;
use powerwhittle_core::Change;
use powerwhittle_core::glam::DVec3;
use powerwhittle_core::toolpath::{Move, MoveKind, Tool, Toolpath};

mod arcs;
mod knife;
mod rotary;

/// A small post written for these tests, in the documented format.
const BASIC: &str = r#"
+ test post
POST_NAME = "Test G-code (mm) (*.nc)"
FILE_EXTENSION = "nc"
UNITS = "MM"
LINE_ENDING = "[13][10]"

VAR SPINDLE_SPEED = [S|A|S|1.0]
VAR FEED_RATE = [F|C|F|1.1]
VAR X_POSITION = [X|A|X|1.3]
VAR Y_POSITION = [Y|A|Y|1.3]
VAR Z_POSITION = [Z|A|Z|1.3]
VAR SAFE_Z_HEIGHT = [SAFEZ|A||1.3]

begin HEADER
"([TOOLPATH_NAME] with [TOOLNAME])"
"G21 G90"
"G0 Z[SAFEZ]"
"[S] M3"

begin RAPID_MOVE
"G0 [X] [Y] [Z]"

begin FIRST_FEED_MOVE
"G1 [X] [Y] [Z] [F]"

begin FEED_MOVE
"G1 [X] [Y] [Z] [F]"

begin TOOLCHANGE
"M5"
"(change to [TOOLNAME])"
"M0"
"[S] M3"

begin FOOTER
"G0 Z[SAFEZ]"
"M5"
"M30"
"#;

fn mv(kind: MoveKind, x: f64, y: f64, z: f64) -> Move {
    Move {
        kind,
        to: DVec3::new(x, y, z),
    }
}

fn toolpath(name: &str, tool: &str) -> Toolpath {
    Toolpath {
        name: name.into(),
        strategy: "profile_toolpath".into(),
        params: serde_json::json!({}),
        tool: Tool {
            name: tool.into(),
            ..Tool::default()
        },
        power: vec![],
        stale: false,
        group: None,
        vectors: vec![],
        moves: vec![
            mv(MoveKind::Rapid, 0.0, 0.0, 5.0),
            mv(MoveKind::Plunge, 0.0, 0.0, -3.0),
            mv(MoveKind::Cut, 25.4, 0.0, -3.0),
            mv(MoveKind::Cut, 25.4, 25.4, -3.0),
            mv(MoveKind::Rapid, 25.4, 25.4, 5.0),
        ],
        visible: true,
        drill_bank: None,
        fallbacks: vec![],
        feeds: vec![],
        across: vec![],
        knife: vec![],
    }
}

fn render(post: &str, toolpaths: Vec<Toolpath>) -> Vec<String> {
    render_for(post, powerwhittle_core::document::Job::default(), toolpaths)
}

fn render_for(
    post: &str,
    job: powerwhittle_core::document::Job,
    toolpaths: Vec<Toolpath>,
) -> Vec<String> {
    let post = Post::parse(post).unwrap();
    assert_eq!(post.line_ending, "\r\n", "LINE_ENDING is honoured");
    render_with(&post, job, toolpaths)
}

fn render_with(
    post: &Post,
    job: powerwhittle_core::document::Job,
    toolpaths: Vec<Toolpath>,
) -> Vec<String> {
    let mut doc = Document {
        job,
        ..Document::default()
    };
    let mut c = Change::builder(&doc);
    for t in toolpaths {
        c.add_toolpath(t);
    }
    doc.apply(&c.finish()).unwrap();
    let made = chrono::NaiveDate::from_ymd_opt(2026, 10, 24)
        .and_then(|d| d.and_hms_opt(9, 37, 0))
        .unwrap();
    let file = File {
        path: std::path::Path::new("/jobs/sign/front.nc"),
        job: Some(std::path::Path::new("/jobs/sign.ccjob")),
        made,
        numbers: &BitNumbers::of_job(&doc, &[], false),
        notes: &[],
    };
    let text = post.render(&doc, &file).unwrap();
    text.lines()
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

#[test]
fn laser_toolpaths_turn_the_jet_on_after_moving_and_off_before_rapids() {
    let post = BASIC.replace(
        "begin HEADER",
        "LASER_SUPPORT = \"YES\"\nVAR POWER = [P|C|S|1.0|10.0]\n\
             begin JET_TOOL_ON\n\"M4 [P]\"\nbegin JET_TOOL_POWER\n\"[P]\"\n\
             begin JET_TOOL_OFF\n\"M5\"\nbegin HEADER",
    );
    let mut laser = toolpath("Burn", "Laser");
    laser.power = vec![0.0, 50.0, 50.0, 80.0, 0.0];
    let lines = render(&post, vec![laser]);
    let at = |text: &str| {
        lines
            .iter()
            .position(|l| l == text)
            .unwrap_or_else(|| panic!("{text} in {lines:?}"))
    };
    let on = at("M4 S500");
    assert!(on > at("G0 X0.000 Y0.000 Z5.000"), "on once it is in place");
    assert!(at("S800") > on, "a new power prints on its own");
    assert!(lines[at("S800") + 1].starts_with("G1 X25.400 Y25.400"));
    let off = lines.iter().rposition(|l| l == "M5").unwrap();
    assert!(
        lines.iter().position(|l| l == "M5").unwrap() < at("G0 X25.400 Y25.400 Z5.000"),
        "off before the rapid"
    );
    assert!(off > on);
}

#[test]
fn a_post_without_laser_support_refuses_laser_toolpaths() {
    let mut laser = toolpath("Burn", "Laser");
    laser.power = vec![0.0, 50.0, 50.0, 50.0, 0.0];
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(laser);
    let change = c.finish();
    doc.apply(&change).unwrap();
    let file = File {
        path: Path::new("x.nc"),
        job: None,
        made: chrono::NaiveDateTime::default(),
        numbers: &BitNumbers::of_job(&doc, &[], false),
        notes: &[],
    };
    let why = Post::parse(BASIC).unwrap().render(&doc, &file).unwrap_err();
    assert!(why.contains("LASER_SUPPORT"), "{why}");
}

#[test]
fn z_zero_on_the_machine_bed_raises_every_z_by_the_thickness() {
    use powerwhittle_core::document::{Job, ZZero};
    let job = Job {
        z_zero: ZZero::MachineBed,
        thickness: 20.0,
        ..Job::default()
    };
    let surface = render(BASIC, vec![toolpath("P", "T")]);
    let bed = render_for(BASIC, job, vec![toolpath("P", "T")]);
    assert!(surface.contains(&"G0 Z5.000".to_owned()), "{surface:?}");
    assert!(bed.contains(&"G0 Z25.000".to_owned()), "{bed:?}");
}

#[test]
fn reads_the_global_settings() {
    let post = Post::parse(BASIC).unwrap();
    assert_eq!(
        (post.name.as_str(), post.extension.as_str(), post.inches),
        ("Test G-code (mm) (*.nc)", "nc", false)
    );
}

#[test]
fn renders_header_moves_and_footer() {
    let lines = render(BASIC, vec![toolpath("Profile 1", "6 mm End Mill")]);
    assert_eq!(
        lines,
        [
            "(Profile 1 with 6 mm End Mill)",
            "G21 G90",
            "G0 Z5.000",
            "S18000 M3",
            "G0 X0.000 Y0.000 Z5.000",
            "G1 X0.000 Y0.000 Z-3.000 F300.0",
            "G1 X25.400 Y0.000 Z-3.000 F1000.0",
            "G1 X25.400 Y25.400 Z-3.000",
            "G0 X25.400 Y25.400 Z5.000",
            "G0 Z5.000",
            "M5",
            "M30",
        ]
    );
}

#[test]
fn a_move_with_its_own_feed_is_written_at_it_and_the_next_back_at_the_tools() {
    // air removal speeds the first cut through the air, then slows to the cutting feed
    let mut fast = toolpath("Profile 1", "6 mm End Mill");
    fast.feeds = vec![0.0, 0.0, 5000.0, 0.0, 0.0];
    let lines = render(BASIC, vec![fast]);
    assert_eq!(
        lines[5..8],
        [
            "G1 X0.000 Y0.000 Z-3.000 F300.0",
            "G1 X25.400 Y0.000 Z-3.000 F5000.0",
            "G1 X25.400 Y25.400 Z-3.000 F1000.0",
        ]
    );
}

#[test]
fn the_same_tool_at_a_new_spindle_speed_sets_the_new_speed() {
    let mut fast = toolpath("A", "6 mm");
    fast.tool.spindle_speed = 18000.0;
    let mut slow = toolpath("B", "6 mm");
    slow.tool.spindle_speed = 12000.0;
    let lines = render(BASIC, vec![fast, slow]);
    let header = lines.iter().position(|l| l == "S18000 M3");
    let second = lines.iter().position(|l| l == "S12000 M3");
    assert!(header.is_some() && second > header, "{lines:#?}");
    assert!(
        !lines.contains(&"M0".to_owned()),
        "no bit change: {lines:#?}"
    );
    // the same speed again writes nothing new
    let lines = render(BASIC, vec![toolpath("A", "6 mm"), toolpath("B", "6 mm")]);
    assert_eq!(lines.iter().filter(|l| l.ends_with("M3")).count(), 1);
}

#[test]
fn a_new_tool_uses_the_toolchange_block() {
    let lines = render(BASIC, vec![toolpath("A", "6 mm"), toolpath("B", "3 mm")]);
    assert!(lines.contains(&"(change to 3 mm)".to_owned()), "{lines:#?}");
    assert_eq!(lines.iter().filter(|l| *l == "M0").count(), 1);
}

/// The G- and M-words of a line of G-code, comments left out and leading zeros dropped
/// (`M06` is `M6`, `G00` is `G0`).
fn gm_words(line: &str) -> Vec<String> {
    let mut plain = String::with_capacity(line.len());
    let mut depth = 0u32;
    for c in line.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    plain
        .split_whitespace()
        .map(str::to_ascii_uppercase)
        .filter(|w| w.starts_with(['G', 'M']))
        .map(|w| {
            let (letter, number) = w.split_at(1);
            let number = number.trim_start_matches('0');
            if number.is_empty() || number.starts_with('.') {
                format!("{letter}0{number}")
            } else {
                format!("{letter}{number}")
            }
        })
        .collect()
}

/// The axis letters a line of G-code moves, comments left out.
fn axis_words(line: &str) -> Vec<char> {
    let plain: String = line.split('(').next().unwrap_or_default().to_owned();
    plain
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .map(|c| c.to_ascii_uppercase())
        .filter(|c| matches!(c, 'X' | 'Y' | 'Z' | 'A'))
        .collect()
}

#[test]
fn every_built_in_post_leaves_spindle_waits_and_bit_changes_to_the_machine() {
    // ISC-48, "G-code says what, the machine decides how": no spin-up wait, no trip to a
    // change position, no bit change made a stop; the post's own M6, the spindle started
    // again, and a lift to the safe height before the first sideways move
    use powerwhittle_core::document::{Along, Job};
    for (file, text) in BUILT_IN {
        let post = Post::parse(text).unwrap_or_else(|e| panic!("{file} loads: {e}"));
        let job = match post.wraps() {
            Some("X") => Job::rotary(300.0, 50.0, Along::Y),
            Some(_) => Job::rotary(300.0, 50.0, Along::X),
            None => Job::default(),
        };
        let lines = render_with(
            &post,
            job,
            vec![toolpath("A", "6 mm"), toolpath("B", "3 mm")],
        );
        let words: Vec<Vec<String>> = lines.iter().map(|l| gm_words(l)).collect();
        let has = |at: usize, codes: &[&str]| words[at].iter().any(|w| codes.contains(&w.as_str()));
        let every = 0..lines.len();
        assert!(
            !every.clone().any(|at| has(at, &["G4"])),
            "{file}: no wait for the spindle: {lines:#?}"
        );
        assert!(
            !every.clone().any(|at| has(at, &["M0", "M1"])),
            "{file}: no stop for a bit change: {lines:#?}"
        );
        let change = every
            .clone()
            .rfind(|&at| has(at, &["M6"]))
            .unwrap_or_else(|| panic!("{file}: the bit change is M6: {lines:#?}"));
        assert!(
            lines[change].split_whitespace().any(|w| w == "T2"),
            "{file}: M6 with the bit number: {lines:#?}"
        );
        let sideways = (change + 1..lines.len())
            .find(|&at| {
                has(at, &["G0", "G1"])
                    && axis_words(&lines[at])
                        .iter()
                        .any(|&c| matches!(c, 'X' | 'Y' | 'A'))
            })
            .unwrap_or_else(|| panic!("{file}: a move after the change: {lines:#?}"));
        assert!(
            (change + 1..sideways).any(|at| has(at, &["M3", "M4"])),
            "{file}: the spindle starts again before the next move: {lines:#?}"
        );
        assert!(
            (change + 1..sideways).any(|at| has(at, &["G0"]) && axis_words(&lines[at]) == ['Z']),
            "{file}: lifts straight up before the first sideways move: {lines:#?}"
        );
    }
}

#[test]
fn after_a_bit_change_the_next_move_says_both_x_and_y() {
    // the controller or sender may take the head elsewhere to change the bit: a post that
    // only prints what changed must not leave out an X or Y the head may no longer be at
    let job = powerwhittle_core::document::Job::default();
    let grbl = Post::parse(include_str!("../posts/grbl_arcs_mm.pp")).unwrap();
    // the first toolpath ends at X25.4 Y25.4; the second starts at the same X
    let mut second = toolpath("B", "3 mm");
    for m in &mut second.moves {
        m.to.x = 25.4 - m.to.x;
    }
    let lines = render_with(&grbl, job, vec![toolpath("A", "6 mm"), second]);
    let change = lines
        .iter()
        .position(|l| l.starts_with("M6"))
        .unwrap_or_else(|| panic!("a bit change: {lines:#?}"));
    let across = lines[change..]
        .iter()
        .find(|l| l.starts_with("G0") && (l.contains('X') || l.contains('Y')))
        .unwrap_or_else(|| panic!("a rapid across: {lines:#?}"));
    assert!(
        across.contains("X25.400") && across.contains("Y0.000"),
        "{lines:#?}"
    );
}

#[test]
fn a_post_of_your_own_keeps_its_bit_change_as_written() {
    // PowerWhittle writes the post's tool change as it is: a stop in it stays the post's
    // own, and nothing is added to it
    let lines = render(BASIC, vec![toolpath("A", "6 mm"), toolpath("B", "3 mm")]);
    let stop = lines
        .iter()
        .position(|l| l == "M0")
        .expect("the post's own stop");
    assert_eq!(
        lines[stop - 2..=stop + 1],
        ["M5", "(change to 3 mm)", "M0", "S18000 M3"]
    );
    assert!(!lines.iter().any(|l| l.starts_with("G4")), "{lines:#?}");
}

#[test]
fn inch_posts_convert_positions_and_feeds() {
    let post = BASIC
        .replace(r#"UNITS = "MM""#, r#"UNITS = "INCHES""#)
        .replace("G21 G90", "G20 G90")
        .replace("[X|A|X|1.3]", "[X|A|X|1.4]");
    let lines = render(&post, vec![toolpath("P", "T")]);
    assert!(
        lines.iter().any(|l| l.starts_with("G1 X1.0000 Y0.000")),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|l| l.ends_with("F39.4")),
        "1000 mm/min is 39.4 in/min: {lines:#?}"
    );
}

#[test]
fn format_flags_multipliers_and_line_numbers() {
    let post = format!(
        "{}\nLINE_NUMBER = 10\nLINE_NUMBER_INCREMENT = 10\nVAR LINE_NUMBER = [N|A|N|1.0]\nVAR Z_POSITION = [Z|A|Z|+08.2]\nVAR FEED_RATE = [F|A|F|1.0|0.5]\n",
        BASIC.replace("\"G0 [X] [Y] [Z]\"", "\"[N] G0 [X] [Y] [Z]\"")
    );
    let lines = render(&post, vec![toolpath("P", "T")]);
    assert!(
        lines.contains(&"N10 G0 X0.000 Y0.000 Z+0005.00".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"N20 G0 X25.400 Y25.400 Z+0005.00".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|l| l.ends_with("F150")),
        "plunge rate 300 x 0.5, as an integer: {lines:#?}"
    );
}

#[test]
fn substitute_replaces_characters_in_names() {
    let post = format!("{BASIC}\nSUBSTITUTE = \"({{)}}\"\n");
    let lines = render(&post, vec![toolpath("Profile (outside)", "6 mm")]);
    assert_eq!(lines[0], "(Profile {outside} with 6 mm)");
}

#[test]
fn unsupported_variables_are_named_not_ignored() {
    let post = BASIC.replace(
        "\"G1 [X] [Y] [Z] [F]\"",
        "\"G1 [X] [Y] [Z] [REVISION] [F]\"",
    );
    assert_eq!(
        Post::parse(&post).unwrap_err(),
        "the post uses [REVISION], which is not supported yet"
    );
}

/// A rotary job 100 mm round (so 1 mm is 3.6 degrees), zeroed on its axis.
fn hundred_round() -> powerwhittle_core::document::Job {
    use powerwhittle_core::document::{Along, Job, ZZero};
    Job {
        z_zero: ZZero::MachineBed,
        ..Job::rotary(300.0, 100.0 / std::f64::consts::PI, Along::X)
    }
}

/// Renders through the default post for `job`.
fn render_default(job: powerwhittle_core::document::Job, toolpaths: Vec<Toolpath>) -> String {
    let mut doc = Document {
        job,
        ..Document::default()
    };
    let mut c = Change::builder(&doc);
    for t in toolpaths {
        c.add_toolpath(t);
    }
    let change = c.finish();
    doc.apply(&change).unwrap();
    let file = File {
        path: std::path::Path::new("/out.nc"),
        job: None,
        made: chrono::NaiveDateTime::default(),
        numbers: &BitNumbers::of_job(&doc, &[], false),
        notes: &[],
    };
    Post::default_for(&doc.job).render(&doc, &file).unwrap()
}

#[test]
fn the_default_post_is_fluidnc_with_a_tool_changer() {
    let g = render_default(
        powerwhittle_core::document::Job::default(),
        vec![toolpath("A", "6 mm"), toolpath("B", "3 mm")],
    );
    assert!(g.contains("M6 T1") && g.contains("M6 T2"), "{g}");
    assert!(g.contains("F1000.0") && !g.contains("G93"), "{g}");
}

#[test]
fn a_post_changes_tools_only_with_a_toolchange_block() {
    assert!(Post::parse(BASIC).unwrap().changes_tools());
    let without = BASIC.replace("begin TOOLCHANGE", "begin UNUSED_BLOCK");
    assert!(!Post::parse(&without).unwrap().changes_tools());
    let job = powerwhittle_core::document::Job::default();
    assert!(Post::default_for(&job).changes_tools());
}

#[test]
fn a_dwelling_drill_waits_after_each_plunge_where_the_post_can() {
    let mut drill = toolpath("Holes", "6 mm");
    drill.params = serde_json::json!({ "dwell": 0.5 });
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(drill);
    doc.apply(&c.finish()).unwrap();
    let file = File {
        path: std::path::Path::new("/out.nc"),
        job: None,
        made: chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
        numbers: &BitNumbers::of_job(&doc, &[], false),
        notes: &[],
    };
    let plain = Post::parse(BASIC).unwrap();
    let why = plain.render(&doc, &file).unwrap_err();
    assert!(why.contains("DWELL_MOVE"), "{why}");
    let dwelling = Post::parse(&format!(
        "{BASIC}\nVAR DWELL_TIME = [DWELL|A|P|1.1]\nbegin DWELL_MOVE\n\"G4 [DWELL]\"\n"
    ))
    .unwrap();
    let g = dwelling.render(&doc, &file).unwrap();
    assert!(g.contains("G4 P0.5"), "{g}");
    // Cut Craft's own posts dwell
    let own = Post::default_for(&doc.job).render(&doc, &file).unwrap();
    assert!(own.contains("G4 P0.5"), "{own}");
}

#[test]
fn rotary_jobs_get_the_default_post_wrapped_onto_a() {
    use powerwhittle_core::document::Along;
    let round = |along| {
        let job = powerwhittle_core::document::Job::rotary(300.0, 50.0, along);
        render_default(job, vec![toolpath("P", "T")])
    };
    // 25.4 mm round a 50 mm cylinder is 58.213 degrees
    let along_x = round(Along::X);
    assert!(
        along_x.contains("G93") && along_x.contains("G94"),
        "{along_x}"
    );
    assert!(
        along_x.contains("X25.400") && along_x.contains("A58.213"),
        "Y goes round a cylinder along X: {along_x}"
    );
    let along_y = round(Along::Y);
    assert!(
        along_y.contains("Y25.400") && along_y.contains("A58.213") && !along_y.contains("X25.400"),
        "X goes round a cylinder along Y: {along_y}"
    );
}

#[test]
fn a_new_feed_rate_starts_with_the_first_feed_move_block() {
    // like most real posts, only FIRST_FEED_MOVE prints the rate
    let post = BASIC.replace(
        "begin FEED_MOVE\n\"G1 [X] [Y] [Z] [F]\"",
        "begin FEED_MOVE\n\"G1 [X] [Y] [Z]\"",
    );
    let lines = render(&post, vec![toolpath("P", "T")]);
    assert!(
        lines.contains(&"G1 X25.400 Y0.000 Z-3.000 F1000.0".to_owned()),
        "after plunging at 300 the cut prints its own 1000: {lines:#?}"
    );
}

#[test]
fn posts_may_define_blocks_cut_craft_never_writes() {
    let post = format!(
        "{BASIC}\nbegin CW_HELICAL_ARC_PLUNGE_MOVE\n\"G2 [X] [Y] [Z] [I] [J] [FP]\"\nbegin REVISION_COMMENT\n\"(revision [REVISION])\"\n"
    );
    let lines = render(&post, vec![toolpath("P", "T")]);
    assert!(
        lines
            .iter()
            .all(|l| !l.starts_with("G2 ") && !l.starts_with("(revision")),
        "{lines:#?}"
    );
}

#[test]
fn variables_without_a_var_line_print_in_default_formats() {
    let post = "POST_NAME = \"Bare\"\nFILE_EXTENSION = \"nc\"\nUNITS = \"MM\"\nLINE_ENDING = \"[13][10]\"\nbegin HEADER\n\"[S] M3 [XLENGTH]\"\n\"G21 G90\"\nbegin RAPID_MOVE\n\"G0 [X] [Y] [Z]\"\nbegin FEED_MOVE\n\"G1 [X] [Y] [Z] [F]\"\n";
    let lines = render(post, vec![toolpath("P", "T")]);
    assert_eq!(
        lines[0], "18000 M3 600.000",
        "rates whole, lengths to 3 places"
    );
    assert!(
        lines.contains(&"G1 25.400 0.000 -3.000 1000".to_owned()),
        "{lines:#?}"
    );
}

#[test]
fn header_variables_describe_the_job_the_file_and_the_time() {
    let post = BASIC.replace(
            "begin HEADER\n",
            "begin HEADER\n\"([TP_FILENAME]|[TP_DIR]|[TP_EXT]|[PATHNAME]|[FILE_NAME]|[FILE_PATHNAME])\"\n\"([DATE] - [TIME])\"\n\"([XLENGTH] [YLENGTH] [ZLENGTH] [XMIN] [XMAX] [YMIN] [YMAX] [ZMIN] [ZMAX])\"\n\"([Z_ORIGIN] / [XY_ORIGIN] / [UNITS] / [TDIA])\"\n\"([PRODUCT] / [POST_NAME] / [FILE_NOTES][TOOLPATH_NOTES][TOOL_NOTES])\"\n",
        );
    let lines = render(&post, vec![toolpath("P", "T")]);
    assert_eq!(
        lines[..5],
        [
            "(front|/jobs/sign|nc|/jobs/sign/front.nc|sign|/jobs/sign.ccjob)",
            "(Saturday October 24 2026 - 09:37 AM)",
            "(600.000 400.000 20.000 0.000 600.000 0.000 400.000 -20.000 0.000)",
            "(Material Surface / Bottom Left Corner / MM / 6.000)",
            &format!(
                "(PowerWhittle {} / Test G-code (mm) (*.nc) / )",
                powerwhittle_build_name::this_name()
            ),
        ]
    );
}

#[test]
fn notes_go_under_the_header_as_comments_only_when_asked() {
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(toolpath("A", "6 mm"));
    doc.apply(&c.finish()).unwrap();
    doc.notes = "# Setup\n- clamp (corners)\nG0 Z-50".into();
    let lines = vec!["Setup".to_owned(), "- clamp [corners]".to_owned()];
    let render = |post: &str, doc: &Document, notes: &[String]| {
        let file = File {
            path: std::path::Path::new("/out.nc"),
            job: None,
            made: chrono::NaiveDateTime::default(),
            numbers: &BitNumbers::of_job(doc, &[], false),
            notes,
        };
        Post::parse(post).unwrap().render(doc, &file).unwrap()
    };
    let post = BASIC.replace(
        "begin HEADER\n",
        "begin HEADER\n\"(top)\"\n\"([FILE_NOTES])\"\n",
    );
    let text = render(&post, &doc, &lines);
    assert!(!text.contains("Job notes"), "off unless asked: {text}");
    // [FILE_NOTES] is one line, and the job's own notes are made safe when none come
    assert!(text.contains("(Setup / - clamp [corners])"), "{text}");
    let text = render(&post, &doc, &[]);
    assert!(
        text.contains("(Setup / - clamp [corners] / G0 Z-50)"),
        "{text}"
    );
    doc.notes_in_gcode = true;
    let text = render(&post, &doc, &lines);
    let at: Vec<&str> = text.lines().collect();
    let top = at.iter().position(|l| *l == "(top)").unwrap();
    let notes = at.iter().position(|l| *l == "(Job notes:)").unwrap();
    assert!(notes > top, "under the header's comments: {text}");
    assert!(
        at[..notes].iter().all(|l| l.starts_with('(')),
        "before any command: {text}"
    );
    assert_eq!(at[notes + 1..notes + 3], ["(Setup)", "(- clamp [corners])"]);
    // a post whose header comments with ; gets ; comments
    let post = "POST_NAME = \"Semi\"\nFILE_EXTENSION = \"gcode\"\nUNITS = \"MM\"\nLINE_ENDING = \"[13][10]\"\nbegin HEADER\n\"; top\"\n\"G21 G90 M3\"\nbegin RAPID_MOVE\n\"G0 [X] [Y] [Z]\"\nbegin FEED_MOVE\n\"G1 [X] [Y] [Z] [F]\"\n";
    let text = render(post, &doc, &lines);
    assert!(text.contains("; Job notes:\r\n; Setup\r\n"), "{text}");
}

#[test]
fn a_tool_changer_numbers_bits_by_their_slot_and_refuses_a_bit_not_loaded() {
    let post = BASIC.replace("begin TOOLCHANGE\n", "begin TOOLCHANGE\n\"M6 T[T]\"\n");
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    for t in [toolpath("A", "6 mm"), toolpath("B", "3 mm")] {
        c.add_toolpath(t);
    }
    doc.apply(&c.finish()).unwrap();
    let render = |slots: &[Option<String>], auto: bool| {
        let numbers = BitNumbers::of_job(&doc, slots, auto);
        let file = File {
            path: std::path::Path::new("/out.nc"),
            job: None,
            made: chrono::NaiveDateTime::default(),
            numbers: &numbers,
            notes: &[],
        };
        Post::parse(&post).unwrap().render(&doc, &file)
    };
    let slots = [None, Some("3 mm".to_owned()), None, Some("6 mm".to_owned())];
    let text = render(&slots, false).unwrap();
    assert!(text.contains("M6 T2"), "3 mm is in slot 2: {text}");
    let unloaded = [Some("6 mm".to_owned())];
    let why = render(&unloaded, false).unwrap_err();
    assert!(
        why.contains("3 mm") && why.contains("magazine") && why.contains("Load it in a slot"),
        "refused, saying what to do: {why}"
    );
    let text = render(&unloaded, true).unwrap();
    assert!(
        text.contains("M6 T2"),
        "3 mm numbered past the last slot: {text}"
    );
    // no tool changer: own numbers, else the next free one
    assert!(render(&[], false).unwrap().contains("M6 T2"));
}

#[test]
fn files_of_one_save_never_give_two_bits_the_same_number() {
    let post = BASIC.replace("begin HEADER\n", "begin HEADER\n\"M6 T[T]\"\n");
    let post = Post::parse(&post).unwrap();
    let mut job = Document::default();
    let mut c = Change::builder(&job);
    for t in [toolpath("A", "6 mm"), toolpath("B", "3 mm")] {
        c.add_toolpath(t);
    }
    job.apply(&c.finish()).unwrap();
    // a file for each bit, numbered with the whole job
    let numbers = BitNumbers::of_job(&job, &[], false);
    let header_numbers: Vec<String> = job
        .toolpaths
        .iter()
        .map(|(&id, _)| {
            let mut one = job.clone();
            one.toolpaths.retain(|&other, _| other == id);
            let file = File {
                path: std::path::Path::new("/out.nc"),
                job: None,
                made: chrono::NaiveDateTime::default(),
                numbers: &numbers,
                notes: &[],
            };
            let text = post.render(&one, &file).unwrap();
            text.lines()
                .find(|l| l.starts_with("M6 "))
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(header_numbers, ["M6 T1", "M6 T2"], "not T1 in both files");
}

#[test]
fn every_made_variant_writes_its_units_tool_changes_arcs_and_wrapping() {
    use powerwhittle_core::document::{Along, Job};
    let mut names: Vec<String> = BUILT_IN
        .iter()
        .map(|(_, text)| Post::parse(text).unwrap().name)
        .collect();
    // the two hand-written FluidNC defaults have tests of their own
    let made = BUILT_IN
        .iter()
        .filter(|(f, _)| !["fluidnc_atc_mm.pp", "fluidnc_atc_wrap_a_mm.pp"].contains(f));
    for (file, text) in made {
        // the test renderer splits on the CR LF line ending
        let post = text.replace(r#"LINE_ENDING = "[10]""#, r#"LINE_ENDING = "[13][10]""#);
        let along = if file.contains("wrap_y") {
            Some(Along::X)
        } else if file.contains("wrap_x") {
            Some(Along::Y)
        } else {
            None
        };
        let two = vec![toolpath("A", "6 mm"), toolpath("B", "3 mm")];
        let job = along.map_or_else(Job::default, |a| Job::rotary(300.0, 50.0, a));
        let lines = render_for(&post, job, two);
        let any = |s: &str| lines.iter().any(|l| l.contains(s));
        let has = |s: &str| lines.iter().any(|l| l == s);
        assert_eq!(any("G20"), file.contains("inch"), "{file}");
        if file.starts_with("mach3") {
            assert!(has("T2 M6") && !any("TT"), "{file}: {lines:?}");
        } else {
            assert!(has("M6 T2") && !has("M0"), "{file}: {lines:?}");
        }
        assert_eq!(
            has("G91.1"),
            file.starts_with("mach3") && file.contains("arcs"),
            "{file}"
        );
        if along.is_some() {
            assert!(any(" A"), "{file} turns A: {lines:?}");
        }
        if file.contains("g93") {
            let feeds = lines.iter().filter(|l| l.starts_with("G1"));
            assert!(feeds.clone().all(|l| l.contains(" F")), "{file}: {lines:?}");
            assert!(has("G93") && has("G94"), "{file}");
        }
    }
    names.sort();
    names.dedup();
    assert_eq!(names.len(), BUILT_IN.len(), "each has its own name");
}

#[test]
fn tools_used_and_toolpaths_output_list_one_line_each_in_order_of_use() {
    let post = BASIC.replace(
        "begin HEADER\n",
        "begin HEADER\n\"(tool [TOOLS_USED])\"\n\"(path [TOOLPATHS_OUTPUT])\"\n",
    );
    let toolpaths = vec![
        toolpath("A", "6 mm"),
        toolpath("B", "3 mm"),
        toolpath("C", "6 mm"),
    ];
    let lines = render(&post, toolpaths);
    assert_eq!(
        lines[..5],
        [
            "(tool 6 mm)",
            "(tool 3 mm)",
            "(path A)",
            "(path B)",
            "(path C)"
        ]
    );
}

#[test]
fn posts_without_moves_are_rejected() {
    let post = BASIC.replace("begin FEED_MOVE", "begin SOMETHING_ELSE");
    assert_eq!(
        Post::parse(&post).unwrap_err(),
        "the post has no FEED_MOVE block"
    );
}

/// A five-drill bank toolpath of two plunges: holes 0..5 at x = 0, 32... 128, then
/// holes 5 and 6 at x = 160 and 192, each drilled straight down 10 mm.
fn bank_toolpath() -> Toolpath {
    use powerwhittle_core::drill_bank::{Arm, BankHit, BankToolpath, DrillBank, DrillId};
    let bank = DrillBank::new(5, 0, 32.0, 5.0);
    let mut moves = vec![];
    for i in 0..7_i32 {
        let x = 32.0 * f64::from(i);
        moves.push(mv(MoveKind::Rapid, x, 0.0, 5.0));
        moves.push(mv(MoveKind::Plunge, x, 0.0, -10.0));
        moves.push(mv(MoveKind::Rapid, x, 0.0, 5.0));
    }
    let h = |index| DrillId {
        arm: Arm::Horizontal,
        index,
    };
    let hits = vec![
        BankHit {
            start: 0,
            end: 15,
            head: powerwhittle_core::geometry::Point::new(64.0, 0.0),
            drills: (0..5).map(h).collect(),
        },
        BankHit {
            start: 15,
            end: 21,
            // the reference (middle) drill two pitches before the first hole
            head: powerwhittle_core::geometry::Point::new(224.0, 0.0),
            drills: vec![h(0), h(1)],
        },
    ];
    Toolpath {
        strategy: "drill_bank_toolpath".into(),
        moves,
        drill_bank: Some(BankToolpath { bank, hits }),
        fallbacks: vec![],
        feeds: vec![],
        across: vec![],
        ..toolpath("Shelf Pins", "5 mm Drill")
    }
}

const PATTERN: &str = "VAR DRILL_LIST = [DL|D|,| ]\n\
         begin SETUP_DRILL_BANK\n\"(bank on)\"\n\
         begin DRILL_BANK_PATTERN\n\"M100 P[DB] (X[DBX] Y[DBY]) [DL]\"\n\
         begin FINAL_DRILL_BANK_ACTION\n\"(bank off)\"\n\
         begin HEADER";

#[test]
fn a_drill_bank_plunges_once_for_each_pattern_of_drills() {
    let post = BASIC.replace("begin HEADER", PATTERN);
    let lines = render(&post, vec![bank_toolpath()]);
    let at = |text: &str| {
        lines
            .iter()
            .position(|l| l == text)
            .unwrap_or_else(|| panic!("{text} in {lines:?}"))
    };
    let on = at("(bank on)");
    let first = at("M100 P31 (X31 Y0) D1 D2,D4,D8,D16");
    let second = at("M100 P3 (X3 Y0) D1 D2");
    assert!(on < first && first < second && second < at("(bank off)"));
    // the head goes where its reference drill is: one plunge a hit, not a hole
    let plunges: Vec<&String> = lines.iter().filter(|l| l.contains("Z-10.000")).collect();
    assert_eq!(plunges.len(), 2, "{lines:?}");
    assert!(
        lines[first + 1].starts_with("G0 X64.000 Y0.000"),
        "{lines:?}"
    );
    assert!(
        lines[second + 1].starts_with("G0 X224.000 Y0.000"),
        "{lines:?}"
    );
}

#[test]
fn a_way_round_a_keep_out_zone_before_a_plunge_still_plunges_once() {
    let mut t = bank_toolpath();
    // a waypoint leading into the second hit, as keep-out routing puts there
    t.moves.insert(15, mv(MoveKind::Rapid, 150.0, 40.0, 5.0));
    let bank = t.drill_bank.as_mut().unwrap();
    bank.hits[1].end += 1;
    let post = BASIC.replace("begin HEADER", PATTERN);
    let lines = render(&post, vec![t]);
    let plunges = lines.iter().filter(|l| l.contains("Z-10.000")).count();
    assert_eq!(plunges, 2, "{lines:?}");
}

#[test]
fn a_per_drill_post_extends_and_retracts_only_the_drills_that_change() {
    let post = BASIC.replace(
        "begin HEADER",
        "begin SETUP_DRILL_BANK\n\"(bank on)\"\n\
             begin DRILL_BANK_EXTEND_DRILL\n\"M61 P[CD]\"\n\
             begin DRILL_BANK_RETRACT_DRILL\n\"M62 P[CD]\"\n\
             begin FINAL_DRILL_BANK_ACTION\n\"(bank off)\"\n\
             begin HEADER",
    );
    let lines = render(&post, vec![bank_toolpath()]);
    let bank: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with("M6") || l.starts_with("(bank"))
        .collect();
    assert_eq!(
        bank,
        [
            "(bank on)",
            "M61 P1",
            "M61 P2",
            "M61 P4",
            "M61 P8",
            "M61 P16",
            // the second plunge keeps 1 and 2 down
            "M62 P4",
            "M62 P8",
            "M62 P16",
            // all up again before leaving
            "M62 P1",
            "M62 P2",
            "(bank off)",
        ]
    );
}

#[test]
fn a_post_without_drill_bank_blocks_refuses_drill_bank_toolpaths() {
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(bank_toolpath());
    doc.apply(&c.finish()).unwrap();
    let file = File {
        path: Path::new("x.nc"),
        job: None,
        made: chrono::NaiveDateTime::default(),
        numbers: &BitNumbers::of_job(&doc, &[], false),
        notes: &[],
    };
    let why = Post::parse(BASIC).unwrap().render(&doc, &file).unwrap_err();
    assert!(
        why.starts_with("Shelf Pins uses a drill bank") && why.contains("SETUP_DRILL_BANK"),
        "{why}"
    );
    // both modes at once cannot be told apart
    let both = BASIC.replace(
        "begin HEADER",
        &format!(
            "{PATTERN}\nbegin DRILL_BANK_EXTEND_DRILL\n\"M61\"\n\
                 begin DRILL_BANK_RETRACT_DRILL\n\"M62\"\nbegin HEADER"
        ),
    );
    let why = Post::parse(&both).unwrap().render(&doc, &file).unwrap_err();
    assert!(why.contains("not both"), "{why}");
}

#[test]
fn machines_keep_their_post_after_the_rename_to_powerwhittle() {
    use super::*;
    let names: Vec<String> = BUILT_IN
        .iter()
        .map(|(_, text)| Post::parse(text).unwrap().name)
        .collect();
    assert!(
        names.iter().all(|n| n.starts_with("PowerWhittle ")),
        "{names:?}"
    );
    for name in &names {
        let old = name.replacen("PowerWhittle ", "Cut Craft ", 1);
        assert_eq!(renamed(&old).as_ref(), Some(name), "{old}");
        assert_eq!(renamed(name), None, "{name} is a name posts have now");
    }
    // an old rotary name goes through both renames
    assert_eq!(
        renamed("Cut Craft GRBL Wrap Y to A G93 (mm) (*.nc)").as_deref(),
        Some("PowerWhittle grblHAL Rotary A, cylinder along X, G93 (mm) (*.nc)")
    );
    // a custom post someone named like a built-in one keeps its name
    assert_eq!(renamed("Cut Craft GRBL Arcs (mm) (*.nc) - Custom"), None);
}

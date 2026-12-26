//! Knife posts: the knife axis (C) written from each move's blade heading, with the machine's
//! blade zero, direction and unwinding, along lines and arcs.

use super::*;
use powerwhittle_core::knife_axis::KnifeAxis;

/// [`BASIC`] turning a knife with C.
fn knife_post() -> String {
    BASIC
        .replace(
            "begin HEADER\n",
            "KNIFE_AXIS = \"C\"\nVAR KNIFE_ANGLE = [KNIFE|C|C|1.3]\nbegin HEADER\n",
        )
        .replace("[X] [Y] [Z]", "[X] [Y] [KNIFE] [Z]")
}

/// A knife cutting up the +Y side of a square and then along -X, lifting at the corner.
fn knife_toolpath() -> Toolpath {
    let mut t = toolpath("Knife", "Blade");
    t.strategy = "drag_knife_toolpath".into();
    t.moves = vec![
        mv(MoveKind::Rapid, 10.0, 0.0, 5.0),
        mv(MoveKind::Plunge, 10.0, 0.0, -1.0),
        mv(MoveKind::Cut, 10.0, 10.0, -1.0),
        mv(MoveKind::Rapid, 10.0, 10.0, 5.0),
        mv(MoveKind::Rapid, 10.0, 10.0, 5.0),
        mv(MoveKind::Plunge, 10.0, 10.0, -1.0),
        mv(MoveKind::Cut, 0.0, 10.0, -1.0),
        mv(MoveKind::Rapid, 0.0, 10.0, 5.0),
    ];
    t.knife = vec![90.0, 90.0, 90.0, 90.0, 180.0, 180.0, 180.0, 180.0];
    t
}

fn knife_lines(axis: KnifeAxis, toolpaths: Vec<Toolpath>) -> Vec<String> {
    let post = Post::parse(&knife_post()).unwrap().with_knife(axis);
    render_with(
        &post,
        powerwhittle_core::document::Job::default(),
        toolpaths,
    )
}

/// The C value each line prints, if any.
fn c_words(lines: &[String]) -> Vec<f64> {
    lines
        .iter()
        .flat_map(|l| l.split_whitespace())
        .filter_map(|w| w.strip_prefix('C')?.parse().ok())
        .collect()
}

#[test]
fn a_knife_post_writes_c_from_each_heading_turning_only_in_the_air() {
    let lines = knife_lines(KnifeAxis::default(), vec![knife_toolpath()]);
    assert!(
        lines.contains(&"G0 X10.000 Y0.000 C90.000 Z5.000".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"G0 X10.000 Y10.000 C180.000 Z5.000".to_owned()),
        "turned while lifted: {lines:#?}"
    );
    // C only where it changes
    assert_eq!(c_words(&lines), [90.0, 180.0], "{lines:#?}");
}

#[test]
fn the_blade_zero_and_direction_set_what_c_reads() {
    let axis = KnifeAxis {
        blade_zero: 90.0,
        reverse: true,
        unwind_after: 0,
    };
    let lines = knife_lines(axis, vec![knife_toolpath()]);
    // facing +Y is C=0; a quarter turn counterclockwise is -90 when +C turns clockwise
    assert_eq!(c_words(&lines), [0.0, -90.0], "{lines:#?}");
}

#[test]
fn c_counts_on_past_a_whole_turn_and_unwinds_only_while_lifted() {
    let mut t = knife_toolpath();
    // round and round: 90 → 450 cutting, then lifted
    t.knife = vec![90.0, 90.0, 450.0, 450.0, 450.0, 450.0, 450.0, 450.0];
    let kept = knife_lines(KnifeAxis::default(), vec![t.clone()]);
    assert!(
        c_words(&kept).contains(&450.0),
        "never snaps back: {kept:#?}"
    );
    let unwound = knife_lines(
        KnifeAxis {
            unwind_after: 1,
            ..KnifeAxis::default()
        },
        vec![t],
    );
    let cs = c_words(&unwound);
    assert_eq!(cs, [90.0, 450.0, 90.0], "{unwound:#?}");
    // the unwinding turn is on a move clear of the material
    let at = unwound
        .iter()
        .position(|l| l.contains("C90.000") && l.starts_with("G0 X10.000 Y10.000"));
    assert!(at.is_some(), "{unwound:#?}");
}

#[test]
fn a_toolpath_turning_its_knife_needs_a_knife_post() {
    let post = Post::parse(BASIC).unwrap();
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(knife_toolpath());
    doc.apply(&c.finish()).unwrap();
    let why = post.can_write(&doc, &doc.toolpaths.values().collect::<Vec<_>>());
    assert!(why.unwrap_err().contains("Knife C posts"));
    // a knife post writes other toolpaths as they are, C left where it is
    let lines = knife_lines(KnifeAxis::default(), vec![toolpath("P", "T")]);
    assert!(c_words(&lines).is_empty(), "{lines:#?}");
}

#[test]
fn a_knife_post_refuses_a_rotary_job_and_a_rotary_post_with_a_knife() {
    let post = Post::parse(&knife_post()).unwrap();
    let doc = Document {
        job: hundred_round(),
        ..Document::default()
    };
    assert!(post.can_write(&doc, &[]).unwrap_err().contains("rotary"));
    let both = knife_post().replace("KNIFE_AXIS", "ROTARY_WRAP_Y = \"A\"\nKNIFE_AXIS");
    assert!(Post::parse(&both).unwrap_err().contains("not both"));
}

#[test]
fn arcs_carry_c_evenly_round_them() {
    // a quarter circle about (0, 0), radius 10, counterclockwise from (10, 0) to (0, 10): the
    // blade faces along the tangent, 90° at the start to 180° at the end
    let post = knife_post().replace(
        "begin FOOTER",
        "begin CW_ARC_MOVE\n\"G2 [X] [Y] [KNIFE] [Z] [I] [J]\"\n\nbegin CCW_ARC_MOVE\n\"G3 [X] [Y] [KNIFE] [Z] [I] [J]\"\n\nbegin FOOTER",
    );
    let mut t = toolpath("Knife", "Blade");
    let mut moves = vec![
        mv(MoveKind::Rapid, 10.0, 0.0, 5.0),
        mv(MoveKind::Plunge, 10.0, 0.0, -1.0),
    ];
    let mut knife = vec![90.0, 90.0];
    for i in 1..=18 {
        let a = f64::from(i) * 5.0;
        let r = a.to_radians();
        moves.push(mv(MoveKind::Cut, 10.0 * r.cos(), 10.0 * r.sin(), -1.0));
        knife.push(90.0 + a);
    }
    moves.push(mv(MoveKind::Rapid, 0.0, 10.0, 5.0));
    knife.push(180.0);
    t.moves = moves;
    t.knife = knife;
    let post = Post::parse(&post).unwrap().with_knife(KnifeAxis::default());
    let lines = render_with(
        &post,
        powerwhittle_core::document::Job::default(),
        vec![t.clone()],
    );
    let arc = lines.iter().find(|l| l.starts_with("G3")).expect("an arc");
    assert!(arc.contains("C180.000"), "{lines:#?}");
    // headings that do not turn evenly round it keep their lines
    t.knife[10] += 20.0;
    let lines = render_with(&post, powerwhittle_core::document::Job::default(), vec![t]);
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("G1") && l.contains("C155.000")),
        "{lines:#?}"
    );
}

#[test]
fn every_knife_c_post_writes_c_on_every_move_and_no_a() {
    for (file, text) in BUILT_IN.iter().filter(|(f, _)| f.contains("knife_c")) {
        let post = Post::parse(text).unwrap();
        assert_eq!(post.knife_axis(), Some("C"), "{file}");
        assert!(post.wraps().is_none(), "{file}");
        let mut lines = vec![];
        for block in ["RAPID_MOVE", "FEED_MOVE", "CW_ARC_MOVE", "CCW_ARC_MOVE"] {
            lines.extend(post.blocks.get(block).into_iter().flatten());
        }
        assert!(
            lines.iter().all(|l| l.contains("[KNIFE]")),
            "{file}: {lines:?}"
        );
        assert!(text.contains("Knife C"), "{file}");
    }
    let count = BUILT_IN
        .iter()
        .filter(|(f, _)| f.contains("knife_c"))
        .count();
    assert_eq!(
        count, 12,
        "grblHAL, FluidNC and Mach3 × arcs/straight × mm/inch"
    );
}

#[test]
fn a_knife_post_never_told_the_machines_blade_refuses_to_guess() {
    // no machine with a knife axis told it where the blade faces at C0
    let post = Post::parse(&knife_post()).unwrap();
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(knife_toolpath());
    doc.apply(&c.finish()).unwrap();
    let why = post
        .can_write(&doc, &doc.toolpaths.values().collect::<Vec<_>>())
        .unwrap_err();
    assert!(why.contains("Fourth axis"), "{why}");
    // toolpaths that don't turn the knife are written as they are
    let plain = Post::parse(&knife_post()).unwrap();
    assert!(
        render_with(
            &plain,
            powerwhittle_core::document::Job::default(),
            vec![toolpath("P", "T")]
        )
        .len()
            > 3
    );
}

#[test]
fn a_knife_axis_toolpath_that_lost_its_angles_is_refused() {
    let mut t = knife_toolpath();
    t.params = serde_json::json!({ "blade_turned_by": "knife_axis" });
    t.knife.clear();
    let post = Post::parse(&knife_post())
        .unwrap()
        .with_knife(KnifeAxis::default());
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(t);
    doc.apply(&c.finish()).unwrap();
    let why = post
        .can_write(&doc, &doc.toolpaths.values().collect::<Vec<_>>())
        .unwrap_err();
    assert!(why.contains("calculate it again"), "{why}");
}

#[test]
fn every_knife_axis_toolpath_whose_angles_no_longer_fit_its_moves_is_refused() {
    // the first is sound; the second gained a move its angles don't know of
    let mut broken = knife_toolpath();
    broken.name = "Broken".into();
    broken.moves.push(mv(MoveKind::Rapid, 0.0, 10.0, 6.0));
    let post = Post::parse(&knife_post())
        .unwrap()
        .with_knife(KnifeAxis::default());
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    c.add_toolpath(knife_toolpath());
    c.add_toolpath(broken);
    doc.apply(&c.finish()).unwrap();
    let why = post
        .can_write(&doc, &doc.toolpaths.values().collect::<Vec<_>>())
        .unwrap_err();
    assert!(
        why.contains("\"Broken\"") && why.contains("no longer match"),
        "{why}"
    );
}

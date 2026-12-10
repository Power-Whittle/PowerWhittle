use super::*;
use crate::feeds_speeds::CutResult;
use crate::toolpath::Move;
use glam::DVec3;

const SPINDLE: SpindleLimits = SpindleLimits {
    min_rpm: 8000.0,
    max_rpm: 24000.0,
    max_feed: 20000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

fn bit(shape: ToolShape, stepover: f64) -> Tool {
    Tool {
        name: "Bit".into(),
        shape,
        stepover,
        diameter: 6.35,
        flutes: 2,
        feed_rate: 1800.0,
        spindle_speed: 18000.0,
        pass_depth: 3.0,
        plunge_rate: 500.0,
        ..Tool::default()
    }
}

fn holding(tool: Tool) -> ToolDatabase {
    ToolDatabase {
        tools: vec![tool],
        ..ToolDatabase::default()
    }
}

fn one(name: &str) -> Pick {
    Pick::Materials(vec![name.into()])
}

/// A toolpath over `vectors`, cutting 3 mm deep with `tool`.
fn toolpath(strategy: &str, tool: Tool, vectors: Vec<EntityId>) -> Toolpath {
    let cut = |x: f64| Move {
        kind: MoveKind::Cut,
        to: DVec3::new(x, 0.0, -3.0),
    };
    let empty: Toolpath = serde_json::from_value(serde_json::json!({
        "name": "Cut", "strategy": strategy, "params": {}, "tool": tool, "moves": [],
    }))
    .unwrap();
    Toolpath {
        vectors,
        moves: vec![cut(0.0), cut(10.0)],
        ..empty
    }
}

#[test]
fn only_clearing_a_flat_area_with_a_flat_bit_is_fed_faster_for_a_thin_stepover() {
    let flat = bit(ToolShape::EndMill, 0.2);
    for strategy in CLEARING {
        assert_eq!(thinned_step(strategy, &flat), Some(0.2), "{strategy}");
    }
    for strategy in [
        "profile_toolpath",
        "vcarve_toolpath",
        "3d_finishing_toolpath",
        "",
    ] {
        assert_eq!(thinned_step(strategy, &flat), None, "{strategy}");
    }
    for shape in [ToolShape::VBit, ToolShape::BallNose, ToolShape::Laser] {
        assert_eq!(thinned_step("pocket_toolpath", &bit(shape, 0.2)), None);
    }
    let of = |stepover| thinned_step("pocket_toolpath", &bit(ToolShape::EndMill, stepover));
    assert_eq!((of(0.5), of(0.0)), (None, None));
    let tapered = Tool { taper: 5.0, ..flat };
    assert_eq!(thinned_step("pocket_toolpath", &tapered), None);
}

#[test]
fn a_pocket_with_a_thin_stepover_feeds_faster_than_a_profile() {
    let tools = holding(bit(ToolShape::EndMill, 0.4));
    let library = MaterialLibrary::starter();
    let feeds = Feeds {
        tools: &tools,
        library: &library,
        spindle: SPINDLE,
    };
    let maple = one("Hard Maple");
    let feed = |strategy: &str, step| {
        let tool = feeds.pick("Bit", strategy, Some(&maple), step).unwrap();
        tool.feed_rate
    };
    let profile = feed("profile_toolpath", Some(0.15));
    assert!(feed("pocket_toolpath", Some(0.15)) > 1.2 * profile);
    // without one given, the bit's own
    assert!(feed("pocket_toolpath", None) > profile);
    assert!((feed("pocket_toolpath", Some(0.5)) - profile).abs() < 1e-9);
    let why = feeds
        .why("Bit", "pocket_toolpath", Some(&maple), Some(0.15))
        .unwrap();
    assert!((why.feed.floor() - feed("pocket_toolpath", Some(0.15))).abs() < 1e-9);
}

#[test]
fn whatever_is_picked_is_for_the_material_named_and_inside_what_it_allows() {
    let library = MaterialLibrary::starter();
    let mut doc = crate::testing::two_layers();
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    let results = [
        None,
        Some(CutResult::BurnOrDust),
        Some(CutResult::ChatterOrBogging),
    ];
    for (step, result) in [0.05, 0.2, 0.4, 0.9]
        .into_iter()
        .flat_map(|s| results.map(|r| (s, r)))
    {
        for m in &library.materials {
            let mut tool = bit(ToolShape::EndMill, step);
            if let Some(result) = result {
                tool.nudge_mut(&m.name).report(result, 0);
            }
            let tools = holding(tool);
            let feeds = Feeds {
                tools: &tools,
                library: &library,
                spindle: SPINDLE,
            };
            doc.sheets[0].material.clone_from(&m.name);
            for strategy in ["pocket_toolpath", "profile_toolpath"] {
                let pick = doc.cutting_pick(ids.clone());
                let tool = feeds.pick("Bit", strategy, pick.as_ref(), None).unwrap();
                let chip = tool.chip_load().unwrap();
                let judged = feeds.judge(&doc, &toolpath(strategy, tool, ids.clone()));
                assert_eq!(judged.unsure, None);
                let allowed = judged.allowed.unwrap();
                assert_eq!(allowed.material, m.name);
                let chip = chip / allowed.thinning;
                assert!(
                    chip > allowed.least * 0.98 && chip < allowed.most * 1.02,
                    "{} {strategy} {step}: {chip} in {allowed:?}",
                    m.name
                );
            }
        }
    }
}

#[test]
fn a_toolpath_with_no_known_material_says_which_layers() {
    let tools = holding(bit(ToolShape::EndMill, 0.4));
    let library = MaterialLibrary::starter();
    let feeds = Feeds {
        tools: &tools,
        library: &library,
        spindle: SPINDLE,
    };
    let mut doc = crate::testing::two_layers();
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    let made = toolpath("profile_toolpath", tools.tools[0].clone(), ids.clone());
    let found = |doc: &Document| {
        let unsure = feeds.judge(doc, &made).unsure?;
        Some((unsure.material, unsure.layers))
    };
    // nothing named in the job: no layer is to blame
    assert_eq!(found(&doc), Some((None, vec![])));
    // one layer named, the other not
    let second = doc.layers[1].id;
    doc.vector_layers.insert(ids[0], second);
    doc.layers[1].material = "Walnut".into();
    let (first, letters) = (doc.layers[0].name.clone(), doc.layers[1].name.clone());
    assert_eq!(found(&doc), Some((None, vec![first])));
    // a name the Materials Library does not have, on a layer or in Job Setup
    let granite = Some("Granite".to_owned());
    doc.layers[0].material = "Walnut".into();
    doc.layers[1].material = "Granite".into();
    assert_eq!(found(&doc), Some((granite.clone(), vec![letters])));
    doc.layers[1].material.clear();
    doc.sheets[0].material = "Granite".into();
    assert_eq!(found(&doc), Some((granite, vec![])));
    doc.sheets[0].material = "Walnut".into();
    assert_eq!(found(&doc), None);
}

#[test]
fn lasers_drills_drag_knives_and_imported_g_code_are_not_judged_by_material() {
    let library = MaterialLibrary::starter();
    let doc = crate::testing::two_layers();
    let judge = |strategy: &str, tool: &Tool, power: &[f64]| {
        let tools = holding(tool.clone());
        let feeds = Feeds {
            tools: &tools,
            library: &library,
            spindle: SPINDLE,
        };
        let made = Toolpath {
            power: power.to_vec(),
            ..toolpath(strategy, tool.clone(), vec![])
        };
        let judged = feeds.judge(&doc, &made);
        assert_eq!(judged.allowed, None);
        judged.unsure
    };
    let mill = bit(ToolShape::EndMill, 0.4);
    assert!(judge("profile_toolpath", &mill, &[]).is_some());
    assert_eq!(judge("import_toolpaths", &mill, &[]), None);
    assert_eq!(judge(crate::drag_knife::STRATEGY, &mill, &[]), None);
    assert_eq!(judge("laser_cut_fill_toolpath", &mill, &[50.0, 50.0]), None);
    let drill = Tool {
        drill_only: true,
        ..mill
    };
    assert_eq!(judge("drilling_toolpath", &drill, &[]), None);
}

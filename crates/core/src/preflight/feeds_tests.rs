use super::super::{Severity, check, not_checked};
use super::*;
use crate::document::{Document, EntityId, Job};
use crate::feeds_speeds::SpindleLimits;
use crate::material_library::MaterialLibrary;
use crate::toolpath::{Move, Tool, ToolDatabase};
use crate::toolpath_feeds::Feeds;
use glam::DVec3;

const SPINDLE: SpindleLimits = SpindleLimits {
    min_rpm: 8000.0,
    max_rpm: 24000.0,
    max_feed: 20000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

/// Two layers of vectors on a board 18 mm thick.
fn job() -> (Document, Vec<EntityId>) {
    let mut doc = crate::testing::two_layers();
    doc.job = Job {
        width: 200.0,
        height: 200.0,
        thickness: 18.0,
        ..Job::default()
    };
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    let second = doc.layers[1].id;
    doc.vector_layers.insert(ids[0], second);
    (doc, ids)
}

fn bit() -> Tool {
    Tool {
        name: "Bit".into(),
        diameter: 6.0,
        flutes: 2,
        feed_rate: 1800.0,
        spindle_speed: 18000.0,
        pass_depth: 3.0,
        plunge_rate: 500.0,
        chip_target: 0.05,
        ..Tool::default()
    }
}

/// A profile `depth` deep cut with `tool`, over `vectors`.
fn profile(name: &str, tool: &Tool, depth: f64, vectors: &[EntityId]) -> Toolpath {
    let to = |kind, x: f64, z: f64| Move {
        kind,
        to: DVec3::new(x, 50.0, z),
    };
    let empty: Toolpath = serde_json::from_value(serde_json::json!({
        "name": name, "strategy": "profile_toolpath", "params": {}, "tool": tool, "moves": [],
    }))
    .unwrap();
    Toolpath {
        vectors: vectors.to_vec(),
        moves: vec![
            to(MoveKind::Rapid, 20.0, 5.0),
            to(MoveKind::Plunge, 20.0, -depth),
            to(MoveKind::Cut, 180.0, -depth),
            to(MoveKind::Rapid, 180.0, 5.0),
        ],
        ..empty
    }
}

/// What `which` finds in `toolpaths`, their bits against a Bit Library holding `listed`.
fn found(
    doc: &Document,
    toolpaths: &[&Toolpath],
    listed: &Tool,
    spindle: SpindleLimits,
    which: Check,
) -> Vec<String> {
    let tools = ToolDatabase {
        tools: vec![listed.clone()],
        ..ToolDatabase::default()
    };
    let library = MaterialLibrary::starter();
    let feeds = Feeds {
        tools: &tools,
        library: &library,
        spindle,
    };
    let limits = Limits {
        library: Some(std::collections::BTreeMap::new()),
        feeds: toolpaths.iter().map(|t| feeds.judge(doc, t)).collect(),
        ..Limits::default()
    };
    let found = check(doc, toolpaths, &limits);
    let of: Vec<_> = found.into_iter().filter(|f| f.check == which).collect();
    assert!(of.iter().all(|f| f.severity == Severity::Warning));
    of.into_iter().map(|f| f.message).collect()
}

#[test]
fn toolpaths_cutting_no_known_material_are_listed_in_one_warning() {
    let (mut doc, ids) = job();
    let both = profile("Outline", &bit(), 3.0, &ids);
    let letters = profile("Letters cut", &bit(), 3.0, &ids[..1]);
    let said = |doc: &Document| found(doc, &[&both, &letters], &bit(), SPINDLE, Check::Material);
    let all = said(&doc);
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(
        all[0].contains("(Outline: no material is set; Letters cut: no material is set)"),
        "{all:?}"
    );
    // the letters' layer named: only the toolpath also on the other layer is left
    doc.layers[1].material = "Walnut".into();
    let first = doc.layers[0].name.clone();
    let all = said(&doc);
    assert!(
        all[0].contains(&format!("(Outline: layer {first} has no material)")),
        "{all:?}"
    );
    doc.layers[0].material = "Granite".into();
    let all = said(&doc);
    assert!(
        all[0].contains(&format!(
            "(Outline: Granite, on layer {first}, is not in the Materials Library)"
        )),
        "{all:?}"
    );
    doc.layers[0].material.clear();
    doc.sheets[0].material = "Walnut".into();
    assert_eq!(said(&doc), Vec::<String>::new());
}

#[test]
fn a_chip_the_material_does_not_allow_is_said_either_way() {
    let (mut doc, ids) = job();
    doc.sheets[0].material = "Walnut".into();
    let said = |feed_rate: f64| {
        let tool = Tool { feed_rate, ..bit() };
        let path = profile("Outline", &tool, 3.0, &ids);
        found(&doc, &[&path], &bit(), SPINDLE, Check::ChipLoad)
    };
    // 18000 rpm on two flutes: 0.05 mm is 1800 mm/min
    assert_eq!(said(1800.0), Vec::<String>::new());
    let thin = said(360.0);
    assert!(
        thin.len() == 1 && thin[0].contains("takes only 0.010 mm, thinner than"),
        "{thin:?}"
    );
    let thick = said(7200.0);
    assert!(
        thick.len() == 1 && thick[0].contains("takes 0.200 mm, thicker than"),
        "{thick:?}"
    );
    // no material: nothing to judge by, and the list says so
    doc.sheets[0].material.clear();
    let path = profile("Outline", &bit(), 3.0, &ids);
    assert_eq!(
        found(&doc, &[&path], &bit(), SPINDLE, Check::ChipLoad),
        Vec::<String>::new()
    );
    let limits = Limits {
        library: Some(std::collections::BTreeMap::new()),
        feeds: vec![crate::toolpath_feeds::Judged::default()],
        ..Limits::default()
    };
    let skipped = not_checked(&doc, &[&path], &limits);
    assert!(skipped.iter().any(|(c, _)| *c == Check::ChipLoad));
}

#[test]
fn a_cut_past_the_spindle_s_power_is_said_only_when_the_machine_gives_its_power() {
    let (mut doc, ids) = job();
    doc.sheets[0].material = "Walnut".into();
    let deep = Tool {
        pass_depth: 12.0,
        ..bit()
    };
    let path = profile("Outline", &deep, 12.0, &ids);
    let weak = SpindleLimits {
        power_kw: 0.02,
        ..SPINDLE
    };
    let said = found(&doc, &[&path], &deep, weak, Check::ChipLoad);
    assert!(said.len() == 1 && said[0].contains("stall"), "{said:?}");
    let unknown = SpindleLimits {
        power_kw: 0.0,
        ..SPINDLE
    };
    assert_eq!(
        found(&doc, &[&path], &deep, unknown, Check::ChipLoad),
        Vec::<String>::new()
    );
    // the pass depth is the bit's most: a shallow cut takes only its own depth
    let shallow = profile("Outline", &deep, 0.1, &ids);
    assert_eq!(
        found(&doc, &[&shallow], &deep, weak, Check::ChipLoad),
        Vec::<String>::new()
    );
}

#[test]
fn one_bit_cutting_two_materials_is_compared_for_each() {
    let (mut doc, ids) = job();
    doc.layers[0].material = "Aluminium 6061".into();
    doc.layers[1].material = "Balsa".into();
    let maker = Tool {
        manufacturer: "Acme".into(),
        ..bit()
    };
    let library = MaterialLibrary::starter();
    let tools = ToolDatabase {
        tools: vec![maker.clone()],
        ..ToolDatabase::default()
    };
    let feeds = Feeds {
        tools: &tools,
        library: &library,
        spindle: SPINDLE,
    };
    let made = |ids: &[EntityId]| {
        let pick = doc.cutting_pick(ids.iter().copied());
        let tool = feeds.pick("Bit", "profile_toolpath", pick.as_ref(), None);
        profile("Cut", &tool.unwrap(), 3.0, ids)
    };
    let (soft, hard) = (made(&ids[..1]), made(&ids[1..]));
    assert!((soft.tool.feed_rate - hard.tool.feed_rate).abs() > 100.0);
    for which in [Check::MakersFigures, Check::ChipLoad, Check::Material] {
        let said = found(&doc, &[&soft, &hard], &maker, SPINDLE, which);
        assert_eq!(said, Vec::<String>::new());
    }
}

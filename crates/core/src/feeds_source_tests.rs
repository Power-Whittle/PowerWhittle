use super::*;
use crate::toolpath::CuttingData;

const SPINDLE: SpindleLimits = SpindleLimits {
    min_rpm: 8000.0,
    max_rpm: 24000.0,
    max_feed: 6000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

fn bit() -> Tool {
    Tool {
        name: "Quarter".into(),
        diameter: 6.35,
        flutes: 2,
        feed_rate: 1800.0,
        spindle_speed: 18000.0,
        pass_depth: 3.0,
        plunge_rate: 500.0,
        ..Tool::default()
    }
}

fn one(name: &str) -> Pick {
    Pick::Materials(vec![name.into()])
}

/// A Bit Library holding `tool`, its active material `active`.
fn holding(tool: Tool, active: &str) -> ToolDatabase {
    ToolDatabase {
        tools: vec![tool],
        material: active.into(),
        ..ToolDatabase::default()
    }
}

/// Where the feeds of `db`'s one bit come from, for `pick`.
fn source(db: &ToolDatabase, pick: Option<&Pick>) -> FeedsSource {
    let name = db.tools[0].name.clone();
    db.feeds_source(&name, pick, &MaterialLibrary::starter(), SPINDLE)
        .unwrap()
}

#[test]
fn no_material_named_is_the_bit_s_own_and_unsure() {
    let db = holding(bit(), "");
    for pick in [None, Some(&Pick::None)] {
        let s = source(&db, pick);
        assert_eq!((&s.from, s.active), (&FeedsFrom::NoMaterial, false));
        assert!(s.unsure());
    }
}

#[test]
fn the_active_material_stands_in_only_when_the_job_names_none_at_all() {
    let db = holding(bit(), "Walnut");
    let s = source(&db, None);
    assert_eq!(s.from, FeedsFrom::Material("Walnut".into()));
    assert!(s.active && !s.unsure());
    let s = source(&db, Some(&Pick::None));
    assert_eq!((&s.from, s.active), (&FeedsFrom::NoMaterial, false));
    let s = source(&db, Some(&one("Cherry")));
    assert_eq!(s.from, FeedsFrom::Material("Cherry".into()));
    assert!(!s.active);
}

#[test]
fn a_class_is_named_with_the_material_whose_feeds_it_uses() {
    let db = holding(bit(), "");
    // picked as a class, by its name, or by the name of an old class it became
    for pick in [
        Pick::Class(MaterialClass::Wood),
        one("Wood"),
        one("Hardwoods"),
    ] {
        let s = source(&db, Some(&pick));
        assert_eq!(
            s.from,
            FeedsFrom::Category {
                class: MaterialClass::Wood,
                material: "Ironwood".into()
            }
        );
        assert!(!s.unsure(), "the slowest of the class is safe");
    }
    // the slowest for this bit, which is not always the hardest
    let s = source(&db, Some(&Pick::Class(MaterialClass::Metals)));
    let FeedsFrom::Category { material, .. } = s.from else {
        panic!("a class: {s:?}")
    };
    let lib = MaterialLibrary::starter();
    let feed = |m: &str| bit().recommend(&one(m), &lib, SPINDLE, None).feed;
    for m in lib.in_class(MaterialClass::Metals) {
        assert!(feed(&material) <= feed(&m.name), "{material}, {}", m.name);
    }
}

#[test]
fn a_material_not_in_the_library_is_named_and_unsure() {
    let db = holding(bit(), "");
    for name in ["Unobtainium", "Mild Steel", "Hard Metals"] {
        let s = source(&db, Some(&one(name)));
        assert_eq!(s.from, FeedsFrom::Unknown(name.into()));
        assert!(s.unsure());
    }
    // the one not known is the one named, whatever the others are
    let two = Pick::Materials(vec!["Walnut".into(), "Unobtainium".into()]);
    assert_eq!(
        source(&db, Some(&two)).from,
        FeedsFrom::Unknown("Unobtainium".into())
    );
    // picked in the Bit Library, not in the job
    let s = source(&holding(bit(), "Unobtainium"), None);
    assert_eq!(s.from, FeedsFrom::Unknown("Unobtainium".into()));
    assert!(s.active);
}

#[test]
fn a_bit_s_own_data_for_the_material_is_sure_even_when_the_library_has_none() {
    let mut tool = bit();
    tool.set_cutting(CuttingData {
        material: "Corkboard".into(),
        feed_rate: 1234.0,
        ..tool.cutting("")
    });
    let s = source(&holding(tool, ""), Some(&one("Corkboard")));
    assert_eq!(s.from, FeedsFrom::BitData("Corkboard".into()));
    assert!(!s.unsure());
}

#[test]
fn a_laser_or_a_drill_is_not_fed_by_material_so_there_is_nothing_to_warn_of() {
    let drill = Tool {
        drill_only: true,
        ..bit()
    };
    for tool in [Tool::laser(), drill] {
        let db = holding(tool, "");
        for pick in [Pick::None, one("Hard Maple"), one("Unobtainium")] {
            let s = source(&db, Some(&pick));
            assert_eq!(s.from, FeedsFrom::NotByMaterial, "{pick:?}");
            assert!(!s.unsure());
        }
    }
}

#[test]
fn a_bit_not_in_the_bit_library_has_no_source() {
    let lib = MaterialLibrary::starter();
    let db = holding(bit(), "");
    assert_eq!(db.feeds_source("Gone", None, &lib, SPINDLE), None);
}

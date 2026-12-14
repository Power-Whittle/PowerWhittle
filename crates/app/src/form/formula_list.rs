//! What a number box takes formulas in: the units it is in, the material's size in them, and
//! the variable list its ƒ button, right-click menu and typing offer (the material's letters,
//! the job's Document Variables, π and the units).

use powerwhittle_bug_report::number::Entry;
use powerwhittle_core::calc::Values;
use powerwhittle_core::document::Units;
use powerwhittle_i18n::tr;

use super::unit_mm;

/// Millimetres in one of the units a box shows a setting stored in `stored` in, in a job in
/// `units`; `None` for a box that is no length (a count, an angle, a percentage), which takes
/// no units in its formulas. A speed is a length a minute, so its length part counts.
pub fn box_mm(stored: Option<&str>, units: Units) -> Option<f64> {
    match (stored?, units) {
        ("mm" | "mm/min", u) => Some(unit_mm(u)),
        ("µm", Units::Inch) => Some(25.4),
        ("µm", Units::Mm) => Some(0.001),
        _ => None,
    }
}

/// `material` (in the job's `units`) as a box in `mm` shows it: its size in the box's units.
pub fn boxed(material: &Values, units: Units, mm: Option<f64>) -> Values {
    let scale = mm.map_or(1.0, |mm| unit_mm(units) / mm);
    Values {
        width: material.width * scale,
        height: material.height * scale,
        thickness: material.thickness * scale,
        variables: material.variables.clone(),
        units: mm,
    }
}

/// A number as the list shows it: the places it needs, no more than four.
fn shown(n: f64) -> String {
    let s = format!("{n:.4}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The variable list of a box with `values` (as [`boxed`] makes them) showing `suffix` after
/// its number (" mm"): the material's letters with their sizes, the job's variables, π, and
/// for a length box the units, each with what one is in the box's units.
pub fn entries(values: &Values, suffix: &str) -> Vec<Entry> {
    let length = values.units.is_some();
    let with_unit = |n: f64| {
        if length {
            format!("{}{suffix}", shown(n))
        } else {
            shown(n)
        }
    };
    let mut out = Vec::new();
    for (name, key, value, also) in [
        (
            "T",
            "formula-list-thickness",
            values.thickness,
            &["thickness", "z"],
        ),
        ("W", "formula-list-width", values.width, &["width", "x"]),
        ("H", "formula-list-height", values.height, &["height", "y"]),
    ] {
        out.push(Entry {
            name: name.into(),
            what: tr!(key),
            value: with_unit(value),
            also: also.iter().map(|a| (*a).to_owned()).collect(),
            unit: false,
        });
    }
    let mut names: Vec<(&String, &f64)> = values.variables.iter().collect();
    names.sort_by_key(|(n, _)| n.to_ascii_lowercase());
    for (name, value) in names {
        out.push(Entry {
            name: name.clone(),
            what: tr!("formula-list-variable"),
            value: shown(*value),
            ..Default::default()
        });
    }
    out.push(Entry {
        name: "P".into(),
        what: tr!("formula-list-pi"),
        value: shown(std::f64::consts::PI),
        also: vec!["pi".into()],
        unit: false,
    });
    if let Some(mm) = values.units {
        for (name, key, one) in [
            ("in", "formula-list-in", 25.4),
            ("ft", "formula-list-ft", 304.8),
            ("mm", "formula-list-mm", 1.0),
            ("cm", "formula-list-cm", 10.0),
            ("m", "formula-list-m", 1000.0),
        ] {
            out.push(Entry {
                name: name.into(),
                what: tr!(key),
                value: with_unit(one / mm),
                also: Vec::new(),
                unit: true,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inch_box() -> Values {
        Values {
            width: 24.0,
            height: 12.0,
            thickness: 0.75,
            variables: [("depth".to_owned(), 0.25)].into(),
            units: Some(25.4),
        }
    }

    #[test]
    fn a_box_knows_its_units_from_the_setting_and_the_job() {
        assert_eq!(box_mm(Some("mm"), Units::Inch), Some(25.4));
        assert_eq!(box_mm(Some("mm"), Units::Mm), Some(1.0));
        assert_eq!(box_mm(Some("mm/min"), Units::Inch), Some(25.4));
        assert_eq!(box_mm(Some("µm"), Units::Mm), Some(0.001));
        assert_eq!(box_mm(Some("µm"), Units::Inch), Some(25.4));
        for not_a_length in [Some("%"), Some("°"), Some("rpm"), None] {
            assert_eq!(box_mm(not_a_length, Units::Mm), None, "{not_a_length:?}");
        }
    }

    #[test]
    fn the_material_is_shown_in_the_boxs_units() {
        let job = Values {
            width: 600.0,
            units: Some(1.0),
            ..Values::default()
        };
        assert_eq!(boxed(&job, Units::Mm, Some(0.001)).width, 600_000.0);
        assert_eq!(boxed(&job, Units::Mm, Some(1.0)).width, 600.0);
        assert_eq!(boxed(&job, Units::Mm, None).units, None);
    }

    #[test]
    fn the_list_names_each_entry_says_what_it_is_and_its_value() {
        let list = entries(&inch_box(), " in");
        let line = |name: &str| {
            let e = list.iter().find(|e| e.name == name).expect(name);
            format!("{} · {} · {}", e.name, e.what, e.value)
        };
        assert_eq!(line("W"), "W · Material width · 24 in");
        assert_eq!(line("T"), "T · Material thickness · 0.75 in");
        assert_eq!(line("depth"), "depth · Document variable · 0.25");
        assert_eq!(line("P"), "P · π, for circles · 3.1416");
        assert_eq!(line("mm"), "mm · millimetres · 0.0394 in");
        assert_eq!(line("ft"), "ft · feet, or ' · 12 in");
        assert_eq!(list.iter().filter(|e| e.unit).count(), 5);
    }

    #[test]
    fn a_box_that_is_no_length_lists_no_units() {
        let count = Values {
            units: None,
            ..inch_box()
        };
        assert!(entries(&count, "").iter().all(|e| !e.unit));
    }
}

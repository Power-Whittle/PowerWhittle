//! Measurement letters and the pictures they are drawn on: each letter on its picture, once
//! in a form, and every picture sharp.

use super::*;

fn lettered() -> Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "cut_depth": { "type": "number", "x-unit": "mm", "x-group": "Cutting Depths",
                           "x-dim": "D", "x-diagram": "diagrams/test.svg" },
            "swivel_depth": { "type": "number", "x-unit": "mm", "x-group": "Cutting Depths",
                              "x-dim": "D2" },
            "passes": { "type": "integer", "x-group": "Cutting Depths" }
        }
    })
}

#[test]
fn a_measurements_letter_is_read_from_its_schema() {
    let f = fields(&lettered());
    assert_eq!(field(&f, "cut_depth").dim.as_deref(), Some("D"));
    assert_eq!(field(&f, "swivel_depth").dim.as_deref(), Some("D2"));
    assert_eq!(field(&f, "passes").dim, None);
    assert_eq!(
        field(&f, "cut_depth").diagram.as_deref(),
        Some("diagrams/test.svg")
    );
}

#[test]
fn a_groups_picture_shows_once_at_its_top_and_each_letter_before_its_name() {
    let f = fields(&lettered());
    let mut params = serde_json::json!({ "cut_depth": 3.0, "swivel_depth": 0.5, "passes": 1 });
    let (texts, mut asked) = drawn_with_pictures(&f, &mut params);
    // egui may lay a first frame out twice
    asked.dedup();
    assert_eq!(asked, ["diagrams/test.svg"], "{texts:?}");
    let at = |t: &str| texts.iter().position(|x| x == t);
    let (d2, swivel) = (at("D2").unwrap(), at("Swivel depth").unwrap());
    assert_eq!(
        swivel,
        d2 + 1,
        "the letter sits right before its name: {texts:?}"
    );
    assert!(at("Cutting Depths").unwrap() < at("D").unwrap());
}

#[test]
fn every_toolpath_depth_has_a_letter_and_its_group_a_picture() {
    let mut found = vec![];
    for (form, schema) in every_form() {
        let all = fields(&schema);
        let depths: Vec<&Field> = all
            .iter()
            .filter(|f| f.group.as_deref() == Some(CUTTING_DEPTHS))
            .collect();
        if depths.is_empty() {
            continue;
        }
        if !depths.iter().any(|f| f.diagram.is_some()) {
            found.push(format!(
                "{form}: Cutting Depths has no picture (`x-diagram`)"
            ));
        }
        for f in depths {
            let length = matches!(&f.kind, Kind::Number { unit: Some(u), .. } if u == "mm");
            if length && f.dim.is_none() {
                found.push(format!("{form}: {} has no letter (`x-dim`)", f.key));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Every lettered field, with the picture shown above it (its group's, its own).
/// A field outside any group may be marked on a picture shown higher up the form, above
/// an earlier field outside a group (Set Size's H, under the W that shows the picture).
fn lettered_fields<'a>(fields: &'a [Field], above: bool, out: &mut Vec<(&'a Field, bool)>) {
    for (i, f) in fields.iter().enumerate() {
        if f.dim.is_some() {
            let pictured = above
                || f.diagram.is_some()
                || f.group.as_ref().is_some_and(|g| {
                    fields
                        .iter()
                        .any(|o| o.group.as_ref() == Some(g) && o.diagram.is_some())
                })
                || (f.group.is_none()
                    && fields[..i]
                        .iter()
                        .any(|o| o.group.is_none() && o.diagram.is_some()));
            out.push((f, pictured));
        }
        if let Kind::Group(inner) = &f.kind {
            lettered_fields(inner, above || f.diagram.is_some(), out);
        }
    }
}

/// Whether `a` and `b` are never shown together: one shows on the values the other hides on.
fn apart(a: &Field, b: &Field) -> bool {
    matches!((&a.when, &b.when), (Some(x), Some(y))
            if x.key == y.key && x.values == y.values && x.show != y.show)
}

#[test]
fn letters_are_unique_in_a_form_and_each_is_on_a_picture_above_it() {
    let mut found = vec![];
    for (form, schema) in every_form() {
        let all = fields(&schema);
        let mut listed = vec![];
        lettered_fields(&all, false, &mut listed);
        let mut seen = std::collections::BTreeMap::new();
        for (f, pictured) in listed {
            let dim = f.dim.as_deref().unwrap_or_default();
            // two settings never shown together may share a letter (V-Carve's flat depth
            // for Fill, its groove depth otherwise)
            if let Some(other) = seen.insert(dim, f)
                && !apart(other, f)
            {
                found.push(format!(
                    "{form}: {dim} names both {} and {}",
                    other.key, f.key
                ));
            }
            if !pictured {
                found.push(format!("{form}: {} has letter {dim} but no picture", f.key));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
fn the_callout_letters_match_the_pictures_and_stand_out_in_both_themes() {
    use crate::options::appearance::contrast;
    let rgb = |c: egui::Color32| [c.r(), c.g(), c.b()];
    // the pictures' magenta in the light theme; a lighter one on the dark panel
    assert_eq!(
        super::dim_colour(false),
        egui::Color32::from_rgb(0xb0, 0x18, 0x7e)
    );
    for dark in [false, true] {
        let panel = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        }
        .panel_fill;
        let ratio = contrast(rgb(super::dim_colour(dark)), rgb(panel));
        assert!(ratio >= 4.5, "dark {dark}: {ratio:.2} to 1");
    }
}

/// Every picture a form names (`x-diagram`), with the fields inside groups.
fn diagrams<'a>(fields: &'a [Field], out: &mut Vec<(&'a str, &'a str)>) {
    for f in fields {
        if let Some(d) = f.diagram.as_deref() {
            out.push((f.key.as_str(), d));
        }
        if let Kind::Group(inner) = &f.kind {
            diagrams(inner, out);
        }
    }
}

#[test]
fn every_form_picture_is_drawn_sharp_as_an_svg() {
    // one look for every diagram: sharp lines at any size, magenta measurements, hairlines
    let mut found = vec![];
    for (form, schema) in every_form() {
        let all = fields(&schema);
        let mut named = vec![];
        diagrams(&all, &mut named);
        for (key, picture) in named {
            if !crate::icons::is_svg(picture) {
                found.push(format!("{form}: {key} shows {picture}, not an SVG"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

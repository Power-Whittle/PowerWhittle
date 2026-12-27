//! Jobs saved before formulas took units open with their formulas in today's language, each
//! still coming to the same number: I and M no longer convert inches and millimeters, `'` is
//! feet in any box, and `3-1/2` is a mixed number ([`crate::calc::upgraded`]). A document
//! variable whose name is now kept for the material, a constant or a unit (T, in, m…) is
//! renamed, `T` becoming `T_1`, in every formula that uses it.

use serde_json::Value;

use crate::calc;
use crate::document::Document;
use crate::formulas::{KEY, box_units, renamed};

/// `doc`'s formulas written in today's language; the variables renamed, each as it was and
/// as it is now, for a note to say so.
pub fn upgrade(doc: &mut Document) -> Vec<(String, String)> {
    let renames = rename_taken(doc);
    let mut values = doc.sum_material();
    values.variables.clone_from(&doc.variables);
    for sum in doc.variable_sums.values_mut() {
        if let Some(now) = calc::upgraded(sum, &values) {
            *sum = now;
        }
    }
    for toolpath in doc.toolpaths.values_mut() {
        upgrade_kept(&mut toolpath.params, &values);
    }
    for made in doc.made_by.values_mut() {
        upgrade_kept(&mut made.settings, &values);
    }
    renames
}

/// The formulas remembered in a command's settings (`params`) written in today's language,
/// each in the units of the box it was typed in.
fn upgrade_kept(params: &mut Value, values: &calc::Values) {
    let Some(kept) = params.get_mut(KEY).and_then(Value::as_object_mut) else {
        return;
    };
    for entry in kept.values_mut() {
        let Some(sum) = entry.get("sum").and_then(Value::as_str) else {
            continue;
        };
        let boxed = calc::Values {
            units: box_units(entry),
            ..values.clone()
        };
        if let Some(now) = calc::upgraded(sum, &boxed) {
            entry["sum"] = Value::from(now);
        }
    }
}

/// Each variable whose name is now kept ([`calc::is_taken`]) renamed `name_1` (or `_2`… when
/// that is taken too), here and in every formula using it.
fn rename_taken(doc: &mut Document) -> Vec<(String, String)> {
    let names: Vec<String> = (doc.variables.keys())
        .chain(doc.variable_sums.keys())
        .filter(|n| calc::is_taken(n))
        .cloned()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut renames: Vec<(String, String)> = Vec::new();
    for was in names {
        let free = |n: &str| {
            !calc::is_taken(n)
                && !(doc.variables.keys())
                    .chain(doc.variable_sums.keys())
                    .any(|k| k.eq_ignore_ascii_case(n))
                && !renames.iter().any(|(_, now)| now.eq_ignore_ascii_case(n))
        };
        // as many names are tried as there are variables and renames, so one is free
        let tries = doc.variables.len() + doc.variable_sums.len() + renames.len() + 1;
        let now = (1..=tries)
            .map(|i| format!("{was}_{i}"))
            .find(|n| free(n))
            .expect("one of as many names as there are variables is free");
        renames.push((was, now));
    }
    if renames.is_empty() {
        return renames;
    }
    let pairs: Vec<(&str, &str)> = renames
        .iter()
        .map(|(w, n)| (w.as_str(), n.as_str()))
        .collect();
    for (was, now) in &renames {
        if let Some(v) = doc.variables.remove(was) {
            doc.variables.insert(now.clone(), v);
        }
        if let Some(s) = doc.variable_sums.remove(was) {
            doc.variable_sums.insert(now.clone(), s);
        }
    }
    for sum in doc.variable_sums.values_mut() {
        *sum = calc::rename_in(sum, &pairs);
    }
    for toolpath in doc.toolpaths.values_mut() {
        if let Some(params) = renamed(&toolpath.params, &pairs) {
            toolpath.params = params;
        }
    }
    for made in doc.made_by.values_mut() {
        if let Some(settings) = renamed(&made.settings, &pairs) {
            made.settings = settings;
        }
    }
    renames
}

#[cfg(test)]
mod tests;

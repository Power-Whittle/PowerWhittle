//! Sums remembered in number boxes. A box given `depth / 2` keeps that sum beside its
//! settings, under [`KEY`]; when a document variable or the material changes, each toolpath
//! whose remembered sums now come to something else takes the new numbers and is marked to
//! recalculate. Its cuts are never changed on their own.

use serde_json::{Map, Value};

use crate::document::{Document, Units};
use crate::{Change, Edit};

/// Where a command's settings keep the sums typed in their boxes:
/// `{"depth": {"sum": "depth / 2", "per": 1.0, "units": "Mm"}}`.
pub const KEY: &str = "$formulas";

/// Remembers `sum` as typed in the box of setting `key` (or forgets it, for `None`): `per`
/// is how many of the kept unit one of the shown is, `units` the job's units then.
pub fn set(params: &mut Value, key: &str, sum: Option<&str>, per: f64, units: Units) {
    let Some(o) = params.as_object_mut() else {
        return;
    };
    match sum {
        Some(sum) => {
            let kept = o.entry(KEY).or_insert_with(|| Value::Object(Map::new()));
            if !kept.is_object() {
                *kept = Value::Object(Map::new());
            }
            kept[key] = serde_json::json!({ "sum": sum, "per": per, "units": units });
        }
        None => {
            if let Some(kept) = o.get_mut(KEY).and_then(Value::as_object_mut) {
                kept.remove(key);
                if kept.is_empty() {
                    o.remove(KEY);
                }
            }
        }
    }
}

/// `params` with each remembered sum worked out again from `doc`'s variables and material,
/// or `None` when every one comes to what it is already (or no longer works out: it keeps
/// its last number). A sum typed while the job was in other units is left alone.
pub fn worked_again(params: &Value, doc: &Document) -> Option<Value> {
    let kept = params.get(KEY)?.as_object()?;
    let mut values = doc.sum_material();
    values.variables = doc.variable_values();
    let units = serde_json::to_value(doc.job.units).ok()?;
    let mut fresh = params.clone();
    let mut changed = false;
    for (key, f) in kept {
        if f.get("units") != Some(&units) {
            continue;
        }
        let (Some(sum), Some(per)) = (f["sum"].as_str(), f["per"].as_f64()) else {
            continue;
        };
        let Some(n) = crate::calc::evaluate(sum, &values) else {
            continue;
        };
        let n = n * per;
        let old = &params[key.as_str()];
        // a whole-number setting stays whole, or it would not read back
        let new = if old.is_i64() || old.is_u64() {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a whole-number setting, a count or a speed, far inside i64"
            )]
            let whole = n.round() as i64;
            Value::from(whole)
        } else {
            Value::from(n)
        };
        let same = match (old.as_f64(), new.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() < 1e-9,
            _ => false,
        };
        if !same && new.as_f64().is_some_and(f64::is_finite) {
            fresh[key.as_str()] = new;
            changed = true;
        }
    }
    changed.then_some(fresh)
}

/// `change` with each toolpath whose remembered sums it makes come to something else
/// following them: its settings take the new numbers and it is marked to recalculate. Only a
/// change of the variables or the material's size is looked at.
pub fn following(doc: &Document, mut change: Change) -> Change {
    let moves_sums = change.edits.iter().any(|e| match e {
        Edit::SetVariables { .. } | Edit::SetVariableSums { .. } => true,
        Edit::SetJob { before, after } => {
            before.thickness != after.thickness
                || before.width != after.width
                || before.height != after.height
                || before.units != after.units
        }
        _ => false,
    });
    if !moves_sums || !doc.toolpaths.values().any(|t| t.params.get(KEY).is_some()) {
        return change;
    }
    let mut after = doc.clone();
    if after.apply(&change).is_err() {
        return change;
    }
    for (&id, toolpath) in &after.toolpaths {
        let Some(params) = worked_again(&toolpath.params, &after) else {
            continue;
        };
        let mut fresh = toolpath.clone();
        fresh.params = params;
        fresh.stale = true;
        change.edits.push(Edit::ReplaceToolpath {
            id,
            before: Box::new(toolpath.clone()),
            after: Box::new(fresh),
        });
    }
    change
}

/// `params` with each remembered sum using a renamed variable (`renames`: was, now) using the
/// new name, or `None` when none uses one.
pub fn renamed(params: &Value, renames: &[(&str, &str)]) -> Option<Value> {
    let kept = params.get(KEY)?.as_object()?;
    let mut fresh = params.clone();
    let mut changed = false;
    for (key, f) in kept {
        let Some(sum) = f["sum"].as_str() else {
            continue;
        };
        let now = crate::calc::rename_in(sum, renames);
        if now != sum {
            fresh[KEY][key.as_str()]["sum"] = Value::from(now);
            changed = true;
        }
    }
    changed.then_some(fresh)
}

/// `change`, made by command `id` from `params`, with the sums remembered in `params` kept on
/// each toolpath it makes or makes again (a command keeps only its own settings), and none
/// when `params` has none. Toolpaths of other commands it changes keep their own.
pub fn onto_toolpaths(id: &str, params: &Value, mut change: Change) -> Change {
    let kept = params.get(KEY).cloned();
    for edit in &mut change.edits {
        let toolpath = match edit {
            Edit::AddToolpath { toolpath, .. } => toolpath,
            // Calculate on a toolpath already made: made again in its place
            Edit::ReplaceToolpath { after, .. } => after,
            _ => continue,
        };
        // only what this command makes: another's toolpaths shown, hidden or renamed keep theirs
        if toolpath.strategy != id {
            continue;
        }
        let Some(o) = toolpath.params.as_object_mut() else {
            continue;
        };
        match &kept {
            Some(k) => {
                o.insert(KEY.into(), k.clone());
            }
            None => {
                o.remove(KEY);
            }
        }
    }
    change
}

#[cfg(test)]
mod tests;

//! Sums remembered in number boxes. A box given `depth / 2` keeps that sum beside its
//! settings, under [`KEY`]; when a document variable or the material changes, each toolpath
//! whose remembered sums now come to something else takes the new numbers and is marked to
//! recalculate. Its cuts are never changed on their own.

use serde_json::{Map, Value};

use crate::document::{Document, EntityId, Units};
use crate::geometry::Path;
use crate::{Change, Edit};

/// Where a command's settings keep the sums typed in their boxes:
/// `{"depth": {"sum": "depth / 2", "per": 1.0, "units": "Mm"}}`.
pub const KEY: &str = "$formulas";

/// Remembers `sum` as typed in the box of setting `key` (or forgets it, for `None`): `per`
/// is how many of the kept unit one of the shown is, `units` the job's units then. Which
/// units the box itself is in is worked out from them ([`box_units`]); [`set_in`] says it.
pub fn set(params: &mut Value, key: &str, sum: Option<&str>, per: f64, units: Units) {
    set_in(params, key, sum, per, units, None);
}

/// [`set`], saying too how many millimetres one of the box's units is (`None` for a box that
/// is no length, or not said), so a formula with units in it works out the same again.
pub fn set_in(
    params: &mut Value,
    key: &str,
    sum: Option<&str>,
    per: f64,
    units: Units,
    mm: Option<f64>,
) {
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
            if let Some(mm) = mm {
                kept[key]["mm"] = Value::from(mm);
            }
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

/// How many millimetres one of the units of the box a remembered sum (`kept`, one entry under
/// [`KEY`]) was typed in is: as said, else from how many of the kept unit one shown was (a
/// box in inches shows 1/25.4 of a millimetre), a millimetre box taken for one with no units
/// said. `None` for a box that is no length.
pub fn box_units(kept: &Value) -> Option<f64> {
    if let Some(mm) = kept.get("mm") {
        return mm.as_f64();
    }
    let per = kept.get("per").and_then(Value::as_f64)?;
    let inch = |n: f64| (per - n).abs() < 1e-9 * n;
    if inch(25.4) || inch(25_400.0) {
        Some(25.4)
    } else if (per - 1.0).abs() < 1e-12 && kept.get("units") == Some(&Value::from("Mm")) {
        Some(1.0)
    } else {
        None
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
        values.units = box_units(f);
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
    if !moves_sums(&change) || !doc.toolpaths.values().any(|t| t.params.get(KEY).is_some()) {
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

/// Whether `change` can make a remembered sum come to something else: it sets the
/// variables, or the material's size or units.
fn moves_sums(change: &Change) -> bool {
    change.edits.iter().any(|e| match e {
        Edit::SetVariables { .. } | Edit::SetVariableSums { .. } => true,
        Edit::SetJob { before, after } => {
            before.thickness != after.thickness
                || before.width != after.width
                || before.height != after.height
                || before.units != after.units
        }
        _ => false,
    })
}

/// `change` with each shape a drawing tool drew from remembered sums drawn again where it is
/// now, when the sums come to something else after it: in its own place, keeping its id.
/// A shape no longer one its tool draws (trimmed, node-edited) or resized by hand since (a
/// box with a sum no longer reads its last number) keeps what it is.
pub fn redrawing(doc: &Document, registry: &crate::command::Registry, change: Change) -> Change {
    if !moves_sums(&change) || !doc.made_by.values().any(|m| m.settings.get(KEY).is_some()) {
        return change;
    }
    let mut after = doc.clone();
    if after.apply(&change).is_err() {
        return change;
    }
    let mut redrawn: Vec<(EntityId, Path, [Edit; 2])> = Vec::new();
    for (&id, made) in &after.made_by {
        let Some(kept) = made.settings.get(KEY).and_then(Value::as_object) else {
            continue;
        };
        let (Some(path), Some(cmd)) = (after.vectors.get(&id), registry.get(&made.tool)) else {
            continue;
        };
        // the shape as it is now, read back by its tool
        let Some(mut now) = cmd.params_from(path, &made.settings) else {
            continue;
        };
        let by_hand = kept.keys().any(|key| {
            match (
                now[key.as_str()].as_f64(),
                made.settings[key.as_str()].as_f64(),
            ) {
                (Some(a), Some(b)) => (a - b).abs() > 1e-6 * b.abs().max(1.0),
                _ => true,
            }
        });
        if by_hand {
            continue;
        }
        now[KEY] = Value::Object(kept.clone());
        let Some(fresh) = worked_again(&now, &after) else {
            continue;
        };
        let Some(drawn) = cmd.run_json(&after, &fresh).ok().and_then(|c| {
            c.edits.into_iter().find_map(|e| match e {
                Edit::Add { path, .. } => Some(path),
                _ => None,
            })
        }) else {
            continue;
        };
        let replace = Edit::Replace {
            id,
            before: path.clone(),
            after: drawn.clone(),
        };
        let mut settings = made.settings.clone();
        if let (Some(s), Some(f)) = (settings.as_object_mut(), fresh.as_object()) {
            for (k, v) in f {
                s.insert(k.clone(), v.clone());
            }
        }
        let remember = Edit::SetMadeBy {
            id,
            before: Some(made.clone()),
            after: Some(crate::document::MadeBy {
                tool: made.tool.clone(),
                settings,
            }),
        };
        redrawn.push((id, drawn, [replace, remember]));
    }
    held_by_rules(doc, change, redrawn)
}

/// `change` with each shape in `redrawn` drawn again, but for one a rule between shapes
/// (Equal to another, Fixed) holds to another size: the rule wins, the shape keeps what it
/// is and its sums let it be, and a note says so.
fn held_by_rules(
    doc: &Document,
    mut change: Change,
    redrawn: Vec<(EntityId, Path, [Edit; 2])>,
) -> Change {
    let mut tried = change.clone();
    tried
        .edits
        .extend(redrawn.iter().flat_map(|(_, _, e)| e.iter().cloned()));
    let mut after = doc.clone();
    let kept = crate::constraint::keeping(doc, tried);
    let solved = after.apply(&kept).is_ok();
    for (id, drawn, edits) in redrawn {
        if solved && after.vectors.get(&id) != Some(&drawn) {
            change.notes.push(
                "A shape drawn from a variable is held to another size by a rule between shapes \
                 (Equal, Fixed), so it keeps that size; free the rule for it to follow"
                    .to_owned(),
            );
            continue;
        }
        change.edits.extend(edits);
    }
    change.notes.dedup();
    change
}

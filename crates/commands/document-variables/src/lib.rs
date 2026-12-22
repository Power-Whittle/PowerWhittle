//! Document Variables: named values kept with the job, used in number fields' sums by name.
//! A value may be a number or a sum of numbers, the material (`thickness`, `width`,
//! `height`) and other variables: `depth = thickness - 2`, `pocket = depth / 2`. A name
//! starts with a letter and then has letters, digits and underscores, and is not one of the
//! material's own words (`width`, `thickness`, `pi`…); a single letter such as `x` may be one.

use powerwhittle_core::document::Document;
use powerwhittle_core::{Change, Command, CommandError, Form, Meta, calc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub struct DocumentVariables;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Variable {
    /// What you type to use it, such as depth
    pub name: String,
    /// A number, or a sum of numbers, other variables and thickness, width or height: 6,
    /// thickness - 2 or depth / 2
    #[serde(deserialize_with = "number_or_sum")]
    pub value: String,
}

/// A variable's value as given: words, or a number as it was before sums were allowed.
fn number_or_sum<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Given {
        Words(String),
        Number(f64),
    }
    Ok(match Given::deserialize(d)? {
        Given::Words(words) => words,
        Given::Number(n) => n.to_string(),
    })
}

/// Named values kept with the job. Make them here: add a row, give it a name and a value,
/// then Apply. A value can be a number or a sum using the material and other variables:
/// thickness - 2, depth / 2 or width - 2 * margin, with + - * / and brackets. Use one in any
/// number field by typing its name, alone or in a sum: depth, depth/2 or depth + 1.5. A sum
/// in a toolpath's field is remembered, so changing a variable here gives that toolpath the
/// new numbers and marks it to recalculate. A name starts with a letter, then
/// letters, digits or _. width, height, thickness and pi are the material's; a single letter is
/// free, and a variable named x or t is used in place of the material's letter.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Every variable; one taken off the list is deleted
    pub variables: Vec<Variable>,
    /// Variables renamed (was, now): the sums in toolpath boxes that use one are given the new
    /// name
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renames: Vec<(String, String)>,
}

impl Command for DocumentVariables {
    const ID: &'static str = "document_variables";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Document Variables",
            group: "Edit",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn initial_params(doc: &Document) -> Params {
        let variables = doc
            .variables
            .iter()
            .map(|(name, value)| Variable {
                name: name.clone(),
                value: doc
                    .variable_sums
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| value.to_string()),
            })
            .collect();
        Params {
            variables,
            renames: Vec::new(),
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let mut typed = BTreeMap::new();
        for v in &p.variables {
            let name = v.name.trim();
            let mut chars = name.chars();
            let named = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !named {
                return Err(CommandError::InvalidParams(format!(
                    "rename \"{name}\": a name starts with a letter, then letters, digits or _"
                )));
            }
            if calc::is_taken(name) {
                return Err(CommandError::InvalidParams(format!(
                    "rename \"{name}\": it already means the material, π or a unit in formulas"
                )));
            }
            if typed.keys().any(|n: &String| n.eq_ignore_ascii_case(name)) {
                return Err(CommandError::InvalidParams(format!(
                    "{name} is named twice. Rename one of them"
                )));
            }
            typed.insert(name.to_owned(), v.value.trim().to_owned());
        }
        let values =
            calc::resolve(&typed, &doc.sum_material()).map_err(CommandError::InvalidParams)?;
        // only the sums are kept as typed: a plain number is its value
        let sums = typed
            .into_iter()
            .filter(|(_, sum)| sum.parse::<f64>().is_err())
            .collect();
        let mut c = Change::builder(doc);
        c.set_variables(values);
        c.set_variable_sums(sums);
        // a toolpath box holding a sum of a renamed variable follows the rename
        let renames: Vec<(&str, &str)> = (p.renames.iter())
            .map(|(was, now)| (was.as_str(), now.as_str()))
            .collect();
        if !renames.is_empty() {
            for (&id, toolpath) in &doc.toolpaths {
                if let Some(params) =
                    powerwhittle_core::formulas::renamed(&toolpath.params, &renames)
                {
                    let mut fresh = toolpath.clone();
                    fresh.params = params;
                    c.replace_toolpath(id, fresh);
                }
            }
        }
        Ok(c.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{after, rejection, run_on};

    fn var(name: &str, value: &str) -> Variable {
        Variable {
            name: name.into(),
            value: value.into(),
        }
    }

    fn with_depth() -> Document {
        after::<DocumentVariables>(&Params {
            variables: vec![var("depth", "6")],
            ..Params::default()
        })
    }

    powerwhittle_core::contract_tests!(DocumentVariables, with_depth);

    #[test]
    fn keeps_the_variables_with_the_job() {
        let doc = after::<DocumentVariables>(&Params {
            variables: vec![var(" depth ", "6"), var("pass_2", "1.5")],
            ..Params::default()
        });
        assert_eq!(doc.variables["depth"], 6.0);
        assert_eq!(doc.variables["pass_2"], 1.5);
        assert!(
            doc.variable_sums.is_empty(),
            "plain numbers are just values"
        );
        assert_eq!(DocumentVariables::initial_params(&doc).variables.len(), 2);
    }

    #[test]
    fn a_variable_can_be_a_sum_of_the_material_and_other_variables() {
        let doc = after::<DocumentVariables>(&Params {
            variables: vec![var("pocket", "depth / 2"), var("depth", "thickness - 2")],
            ..Params::default()
        });
        let t = doc.job.thickness / doc.job.units.per();
        assert_eq!(doc.variables["depth"], t - 2.0);
        assert_eq!(doc.variables["pocket"], (t - 2.0) / 2.0);
        // shown again as typed
        let shown = DocumentVariables::initial_params(&doc).variables;
        let depth = shown.iter().find(|v| v.name == "depth").unwrap();
        assert_eq!(depth.value, "thickness - 2");
    }

    #[test]
    fn a_sum_on_the_material_follows_a_new_thickness() {
        let mut doc = after::<DocumentVariables>(&Params {
            variables: vec![var("depth", "thickness - 2")],
            ..Params::default()
        });
        doc.job.thickness = 30.0 * doc.job.units.per();
        assert_eq!(doc.variable_values()["depth"], 28.0);
    }

    #[test]
    fn undo_takes_back_the_sums_too() {
        let mut doc = after::<DocumentVariables>(&Params {
            variables: vec![var("depth", "6")],
            ..Params::default()
        });
        let change = DocumentVariables::run(
            &doc,
            &Params {
                variables: vec![var("depth", "thickness / 3")],
                ..Params::default()
            },
        )
        .unwrap();
        doc.apply(&change).unwrap();
        assert_eq!(doc.variable_sums["depth"], "thickness / 3");
        doc.apply(&change.inverse()).unwrap();
        assert!(doc.variable_sums.is_empty());
        assert_eq!(doc.variables["depth"], 6.0);
        run_on::<DocumentVariables>(&mut doc, &Params::default());
        assert!(doc.variables.is_empty());
    }

    #[test]
    fn a_number_saved_before_sums_still_reads() {
        let old: Params =
            serde_json::from_str(r#"{"variables":[{"name":"depth","value":6.5}]}"#).unwrap();
        assert_eq!(old.variables[0].value, "6.5");
    }

    #[test]
    fn names_start_with_a_letter_are_not_repeated_or_the_materials() {
        for bad in ["2nd", "a b", "", "x-y"] {
            let why = rejection::<DocumentVariables>(&Params {
                variables: vec![var(bad, "1")],
                ..Params::default()
            });
            assert!(why.contains("starts with a letter"), "{bad}: {why}");
        }
        for taken in ["Width", "thickness", "pi"] {
            let why = rejection::<DocumentVariables>(&Params {
                variables: vec![var(taken, "1")],
                ..Params::default()
            });
            assert!(why.contains("already means"), "{taken}: {why}");
        }
        let twice = rejection::<DocumentVariables>(&Params {
            variables: vec![var("d", "1"), var("D", "2")],
            ..Params::default()
        });
        assert!(twice.contains("named twice"));
    }

    #[test]
    fn a_sum_that_cannot_be_worked_out_is_refused_with_why() {
        let looped = rejection::<DocumentVariables>(&Params {
            variables: vec![var("a", "b + 1"), var("b", "a * 2")],
            ..Params::default()
        });
        assert!(looped.contains("each other"), "{looped}");
        let typo = rejection::<DocumentVariables>(&Params {
            variables: vec![var("depth", "6"), var("half", "dpeth / 2")],
            ..Params::default()
        });
        assert!(typo.contains("dpeth"), "{typo}");
    }
}

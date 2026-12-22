//! Bake Components: the visible components replaced by one holding the model they make, with
//! shape only where they had it (its outline, for a Model Boundary or Create Vector Boundary,
//! is theirs, not the whole job). Each shown level's components are baked into one on that
//! level, so the model looks the same; components on hidden levels are left as they are.

use powerwhittle_core::component::{
    Combine, Component, level_shape_at_resolution, shown_components,
};
use powerwhittle_core::document::Document;
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct BakeComponents;

/// Joins the visible 3D parts into one part holding the same model.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Params {
    /// Bake only the components picked in the Components tab, leaving the rest as they are.
    /// Not on the form, which bakes every visible one; gadgets use it to bake only what they
    /// made
    #[schemars(skip)]
    pub only_selected: bool,
}

impl Command for BakeComponents {
    const ID: &'static str = "bake_components";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Bake Components",
            group: "Modeling",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let mut shown = shown_components(doc);
        if p.only_selected {
            shown.retain(|id| doc.selected_components.contains(id));
            if shown.len() < 2 {
                return Err(CommandError::Failed(
                    "select at least two shown components to bake together".into(),
                ));
            }
        } else if shown.len() < 2 {
            return Err(CommandError::Failed(
                "show at least two components to bake together".into(),
            ));
        }
        // only the components being baked make the baked one's shape
        let mut alone = doc.clone();
        for (id, k) in &mut alone.components {
            k.visible = shown.contains(id);
        }
        let mut c = Change::builder(doc);
        // each shown level's components baked into one on that level, so the level's base
        // height, combine mode and clipping still apply once
        for (&level, _) in doc.levels.iter().filter(|(_, l)| l.visible) {
            let on: Vec<_> = doc
                .level_components(level)
                .into_iter()
                .filter(|id| shown.contains(id))
                .collect();
            if on.is_empty() {
                continue;
            }
            let mut baked = Component::from_material(
                "Baked",
                Combine::Add,
                &level_shape_at_resolution(&alone, level),
            );
            baked.level = level;
            for id in on {
                c.remove_component(id);
            }
            c.add_component(baked);
        }
        let hidden_level = !p.only_selected
            && doc
                .components
                .iter()
                .any(|(id, k)| k.visible && !shown.contains(id));
        if hidden_level {
            c.note(
                "Components on a hidden level were left as they are: show the level and bake \
                 again to bake them too.",
            );
        }
        Ok(c.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::component::model_at_resolution;
    use powerwhittle_core::geometry::Point;
    use powerwhittle_core::testing::two_components;

    powerwhittle_core::contract_tests!(BakeComponents, two_components);

    /// Two components on a first level 2 mm up, and one on a second level that is hidden.
    fn on_levels() -> Document {
        use powerwhittle_core::component::Level;
        let mut doc = two_components();
        let mut c = Change::builder(&doc);
        let mut first = doc.levels[&0].clone();
        first.base_height = 2.0;
        c.set_level(0, Some(first));
        c.set_level(
            1,
            Some(Level {
                name: "Level 2".into(),
                visible: false,
                ..Level::default()
            }),
        );
        let mut hidden = doc.components.values().next().unwrap().clone();
        hidden.level = 1;
        c.add_component(hidden);
        doc.apply(&c.finish()).unwrap();
        doc
    }

    #[test]
    fn levels_keep_their_own_components_and_base_height() {
        let mut doc = on_levels();
        let middle = Point::new(20.0, 20.0);
        let before = model_at_resolution(&doc).at(middle).unwrap();
        let change = BakeComponents::run(&doc, &Params::default()).unwrap();
        assert!(
            change.notes.iter().any(|n| n.contains("hidden level")),
            "{:?}",
            change.notes
        );
        doc.apply(&change).unwrap();
        assert_eq!(
            doc.components.len(),
            2,
            "the hidden level's component stays"
        );
        let after = model_at_resolution(&doc).at(middle).unwrap();
        assert!((before - after).abs() < 1e-9, "{before} {after}");
        let baked = doc.components.values().last().unwrap();
        assert_eq!(baked.level, 0);
        // showing the hidden level again gives the model it would have given
        doc.levels.get_mut(&1).unwrap().visible = true;
        let shown = model_at_resolution(&doc).at(middle).unwrap();
        let mut unbaked = on_levels();
        unbaked.levels.get_mut(&1).unwrap().visible = true;
        let want = model_at_resolution(&unbaked).at(middle).unwrap();
        assert!((shown - want).abs() < 1e-9, "{shown} {want}");
    }

    #[test]
    fn the_baked_component_has_shape_only_where_the_model_has() {
        let mut doc = two_components();
        let change = BakeComponents::run(&doc, &Params::default()).unwrap();
        doc.apply(&change).unwrap();
        let baked = doc.components.values().next().unwrap();
        assert!(
            baked.height_at(Point::new(2.0, 2.0)).is_none(),
            "the empty corner"
        );
        assert!(baked.height_at(Point::new(20.0, 20.0)).is_some());
    }

    #[test]
    fn only_the_selected_components_can_be_baked() {
        use powerwhittle_core::selection::Selection;
        let mut doc = two_components();
        let mut c = Change::builder(&doc);
        let third = doc.components.values().next().unwrap().clone();
        c.add_component(third);
        doc.apply(&c.finish()).unwrap();
        let ids: Vec<_> = doc.components.keys().copied().collect();
        doc.selected_components = ids[1..].iter().copied().collect::<Selection>();
        let p = Params {
            only_selected: true,
        };
        doc.apply(&BakeComponents::run(&doc, &p).unwrap()).unwrap();
        assert_eq!(doc.components.len(), 2, "two baked into one, one left");
        assert!(
            doc.components.contains_key(&ids[0]),
            "the unpicked one stays"
        );
    }

    #[test]
    fn baking_the_selected_needs_two_of_them() {
        let doc = two_components();
        let p = Params {
            only_selected: true,
        };
        let err = BakeComponents::run(&doc, &p).unwrap_err().to_string();
        assert!(err.contains("Select at least two"), "{err}");
    }

    #[test]
    fn the_form_has_no_new_setting_and_still_runs_at_once() {
        let mut r = powerwhittle_core::Registry::default();
        r.add::<BakeComponents>();
        let schema = r.get(BakeComponents::ID).unwrap().schema();
        assert!(
            schema["properties"]
                .as_object()
                .is_none_or(serde_json::Map::is_empty),
            "{schema}"
        );
    }

    #[test]
    fn one_component_makes_the_same_model() {
        let mut doc = two_components();
        let middle = Point::new(20.0, 20.0);
        let before = model_at_resolution(&doc).at(middle);
        let change = BakeComponents::run(&doc, &Params::default()).unwrap();
        doc.apply(&change).unwrap();
        assert_eq!(doc.components.len(), 1);
        let after = model_at_resolution(&doc).at(middle);
        assert!(
            (before.unwrap() - after.unwrap()).abs() < 1e-9,
            "{before:?} {after:?}"
        );
    }
}

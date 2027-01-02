//! Set Size: the selection, or each selected item on its own, sized to a width and height
//! (in millimeters, or as a percentage of the size it has), about an anchor point.

use powerwhittle_core::component::{Combine, Component, Tilt};
use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::ensure_positive;
use powerwhittle_core::geometry::Point;
use powerwhittle_core::glam::DAffine2;
use powerwhittle_core::params::Anchor;
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct SetSize;

/// What is sized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// The whole selection, as one group
    #[default]
    ScaleSelection,
    /// Each selected item on its own, as if it alone were selected. A group, like a word of
    /// text, is one item, and so is a shape with the holes and shapes drawn inside it
    ScaleItemsIndividually,
}

/// What happens to the heights of selected components as they are sized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScaleZ {
    /// Their heights stay as they are
    #[default]
    KeepHeights,
    /// Their heights grow or shrink with them: by the same share as the width and height
    /// with Link XY, else by the smaller of the two
    #[schemars(title = "Auto Scale Z")]
    AutoScaleZ,
    /// They are made the Z Height typed
    #[schemars(title = "Set Z Height")]
    SetZHeight,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the form's own tick boxes, and what it is told about the selection"
)]
pub struct Params {
    #[serde(default)]
    #[schemars(extend("x-widget" = "row"))]
    pub mode: Mode,
    /// The width, or with Percent, the share of the present width
    #[schemars(
        range(min = 0),
        extend("x-unit" = "mm", "x-percent-when" = {"percent": "true"})
    )]
    #[schemars(extend("x-dim" = "W", "x-diagram" = "diagrams/size_wh.svg"))]
    pub width: f64,
    /// The height, or with Percent, the share of the present height. With Link XY, typing
    /// it works out the width to match; items one by one each take this height
    #[schemars(
        range(min = 0),
        extend("x-unit" = "mm", "x-percent-when" = {"percent": "true"})
    )]
    #[schemars(extend("x-dim" = "H"))]
    pub height: f64,
    /// Width and height are percentages of the present size, not millimeters
    #[serde(default)]
    pub percent: bool,
    /// Type the width or the height and the other is worked out, so the shape is not
    /// stretched. Items one by one each keep their own proportions, sized by the box typed
    /// last
    #[schemars(title = "Link XY")]
    pub keep_proportions: bool,
    /// With Link XY, the Height was typed last: sizes go by it (the width is worked out).
    /// With Scale items individually, each item then takes the typed height
    #[serde(default)]
    #[schemars(skip)]
    pub by_height: bool,
    /// Point of the selection that stays put
    pub anchor: Anchor,
    /// Selected components' heights: kept, scaled with the width and height, or set to a
    /// typed Z Height
    #[serde(default)]
    #[schemars(
        title = "Z",
        extend("x-widget" = "row", "x-show-when" = {"components": true})
    )]
    pub scale_z: ScaleZ,
    /// How high the selected components reach above the zero plane: a length even with
    /// Percent. Items one by one each take this height
    #[serde(default)]
    #[schemars(
        title = "Z Height",
        range(min = 0),
        extend("x-unit" = "mm", "x-show-when" = {"components": true, "scale_z": "set_z_height"})
    )]
    pub z_height: f64,
    /// Whether components are selected, so the form shows the Z settings; sizing reads the
    /// selection itself
    #[serde(default)]
    #[schemars(skip)]
    pub components: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            mode: Mode::ScaleSelection,
            width: 100.0,
            height: 100.0,
            percent: false,
            keep_proportions: true,
            by_height: false,
            anchor: Anchor::Center,
            scale_z: ScaleZ::KeepHeights,
            z_height: 0.0,
            components: false,
        }
    }
}

impl Command for SetSize {
    const ID: &'static str = "set_size";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Set Size",
            group: "Transform Objects",
            icon: "drawing/edit_objects/set_size.png",
            shortcut: "T",
            form: Form::Apply,
        }
    }

    /// Starts from the selection's current size, so only the changed value needs typing.
    fn initial_params(doc: &Document) -> Params {
        let sized = doc
            .selection_bounds()
            .map_or_else(Params::default, |b| Params {
                width: b.size().x,
                height: b.size().y,
                ..Params::default()
            });
        Params {
            components: has_components(doc),
            z_height: reach_of(doc, &scaled_in_z(doc)).unwrap_or(0.0),
            ..sized
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let by_height = p.keep_proportions && p.by_height;
        if !by_height {
            ensure_positive("width", p.width)?;
        }
        if !p.keep_proportions || by_height {
            ensure_positive("height", p.height)?;
        }
        let bounds = doc
            .selection_bounds()
            .ok_or(CommandError::NothingSelected)?;
        let scale = |size: Point| -> Option<Point> {
            if size.x <= 0.0 || size.y <= 0.0 {
                return None;
            }
            let (w, h) = if p.percent {
                (size.x * p.width / 100.0, size.y * p.height / 100.0)
            } else {
                (p.width, p.height)
            };
            let (sx, sy) = (w / size.x, h / size.y);
            Some(match (p.keep_proportions, by_height) {
                (true, true) => Point::splat(sy),
                (true, false) => Point::splat(sx),
                (false, _) => Point::new(sx, sy),
            })
        };
        let about = |b: powerwhittle_core::geometry::Rect, by: Point| {
            let a = p.anchor.point(b);
            DAffine2::from_translation(a)
                * DAffine2::from_scale(by)
                * DAffine2::from_translation(-a)
        };
        let in_z = scaled_in_z(doc);
        let set_z = p.scale_z == ScaleZ::SetZHeight && !in_z.is_empty();
        if set_z {
            ensure_positive("Z height", p.z_height)?;
        }
        // the share heights scale by with Auto Scale Z: the smaller of the XY shares
        let auto = |by: Point| by.x.min(by.y);
        let (sized, factors) = if p.mode == Mode::ScaleItemsIndividually {
            // each item (a group, or an outline with what lies inside it) about its own
            // anchor; one without area stays as it is, and so does one without height
            let sized = Change::size_items(doc, &doc.selected_items(true), |b| {
                scale(b.size()).map_or(DAffine2::IDENTITY, |by| about(b, by))
            })?;
            let factor = |id: EntityId| match p.scale_z {
                ScaleZ::KeepHeights => None,
                ScaleZ::AutoScaleZ => scale(doc.components[&id].extent().size()).map(auto),
                ScaleZ::SetZHeight => reach_of(doc, &[id]).map(|reach| p.z_height / reach),
            };
            let factors = in_z
                .iter()
                .filter_map(|&id| factor(id).map(|f| (id, f)))
                .collect();
            (sized, factors)
        } else {
            let Some(by) = scale(bounds.size()) else {
                return Err(CommandError::Failed(
                    "the selection has no area to resize. Select objects that are not flat lines"
                        .into(),
                ));
            };
            let t = about(bounds, by);
            let sized = Change::size_items(doc, &doc.selected_items(false), |_| t)?;
            let factor = match p.scale_z {
                ScaleZ::AutoScaleZ => Some(auto(by)),
                ScaleZ::SetZHeight if set_z => {
                    let reach = reach_of(doc, &in_z).ok_or_else(|| {
                        CommandError::Failed(
                            "the selected components have no height to set. Give them height \
                             with a modeling tool first"
                                .into(),
                        )
                    })?;
                    Some(p.z_height / reach)
                }
                // heights kept, or no component whose height can be set
                ScaleZ::KeepHeights | ScaleZ::SetZHeight => None,
            };
            let factors =
                factor.map_or_else(Vec::new, |f| in_z.iter().map(|&id| (id, f)).collect());
            (sized, factors)
        };
        with_heights_scaled(doc, sized, &factors)
    }
}

/// Whether any component is selected: the form then shows the Z settings.
fn has_components(doc: &Document) -> bool {
    doc.selected_components
        .iter()
        .any(|id| doc.components.contains_key(id))
}

/// The selected components whose heights Z sizing scales: all but multiplying ones, whose
/// heights are factors rather than heights.
fn scaled_in_z(doc: &Document) -> Vec<EntityId> {
    doc.selected_components
        .iter()
        .filter(|id| {
            doc.components
                .get(id)
                .is_some_and(|k| k.combine != Combine::Multiply)
        })
        .copied()
        .collect()
}

/// How far `ids` reach from the zero plane, up or down, with their shaping; `None` when they
/// are flat on it.
fn reach_of(doc: &Document, ids: &[EntityId]) -> Option<f64> {
    let reach = ids
        .iter()
        .filter_map(|id| doc.components[id].height_range())
        .map(|(lo, hi)| lo.abs().max(hi.abs()))
        .fold(0.0, f64::max);
    (reach > 0.0).then_some(reach)
}

/// `sized` (the XY sizing of `doc`), then each component's heights scaled by its factor
/// about the zero plane. The factor goes into its shaping (shape height, base height and
/// tilt), so a shape or texture area made again from its settings keeps it.
fn with_heights_scaled(
    doc: &Document,
    sized: Change,
    factors: &[(EntityId, f64)],
) -> Result<Change, CommandError> {
    let factors: Vec<(EntityId, f64)> = factors
        .iter()
        .copied()
        .filter(|(_, f)| (f - 1.0).abs() > 1e-12)
        .collect();
    if factors.is_empty() {
        return Ok(sized);
    }
    let mut after = doc.clone();
    after
        .apply(&sized)
        .map_err(|e| CommandError::Failed(e.to_string()))?;
    let mut c = Change::builder(&after);
    for (id, factor) in factors {
        let before = &doc.components[&id];
        if doc.job.rotary.is_some() && !before.solid.is_empty() {
            return Err(CommandError::Failed(format!(
                "{} is a full 3D model wrapped round the rotary axis: its height cannot be \
                 scaled here. Use Orientate 3D Model to change its size",
                before.name
            )));
        }
        c.replace_component(id, scaled_z(before, &after.components[&id], factor));
    }
    Ok(sized.then(c.finish()))
}

/// `now` (the component `before` was, sized in XY) with its heights `factor` times as high:
/// its shape and base heights scaled, and its tilt made steeper or flatter so the raised
/// point rises `factor` times as high as it did, wherever the sizing moved it.
fn scaled_z(before: &Component, now: &Component, factor: f64) -> Component {
    let mut out = now.clone();
    let shaping = &mut out.shaping;
    shaping.shape_height *= factor;
    shaping.base_height *= factor;
    if let (Some(tilt), Some(was)) = (&mut shaping.tilt, before.shaping.tilt) {
        let length = |t: Tilt| Point::from(t.toward).distance(t.pivot.into());
        let (then, since) = (length(was), length(*tilt));
        if since > f64::EPSILON {
            let rise = tilt.angle.to_radians().tan() * factor * then / since;
            tilt.angle = rise.atan().to_degrees();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    powerwhittle_core::contract_tests!(SetSize);

    use powerwhittle_core::testing::{after, sample_document};

    fn bounds(p: &Params) -> powerwhittle_core::geometry::Rect {
        after::<SetSize>(p).selection_bounds().unwrap()
    }

    #[test]
    fn percentages_and_items_one_by_one() {
        use powerwhittle_core::testing::{document_with, square};
        let mut doc = document_with(vec![square(0.0, 0.0, 10.0), square(50.0, 0.0, 20.0)]);
        doc.selection = doc.vectors.keys().copied().collect();
        let p = Params {
            mode: Mode::ScaleItemsIndividually,
            width: 50.0,
            height: 50.0,
            percent: true,
            anchor: Anchor::BottomLeft,
            ..Params::default()
        };
        let change = SetSize::run(&doc, &p).unwrap();
        doc.apply(&change).unwrap();
        let sizes: Vec<f64> = doc.vectors.values().map(|v| v.bounds().size().x).collect();
        assert_eq!(sizes, [5.0, 10.0], "each halved, about its own corner");
        let corners: Vec<f64> = doc.vectors.values().map(|v| v.bounds().min.x).collect();
        assert_eq!(corners, [0.0, 50.0]);
        // as a selection, 200% doubles the whole group about its center
        let p = Params {
            width: 200.0,
            height: 200.0,
            percent: true,
            ..Params::default()
        };
        let before = doc.selection_bounds().unwrap();
        doc.apply(&SetSize::run(&doc, &p).unwrap()).unwrap();
        let after = doc.selection_bounds().unwrap();
        assert!((after.size().x - 2.0 * before.size().x).abs() < 1e-9);
        assert!(after.center().distance(before.center()) < 1e-9);
    }

    #[test]
    fn items_one_by_one_keep_their_holes_and_groups_whole() {
        use powerwhittle_core::testing::{document_with, square};
        // a 20 mm square with a 10 mm hole, and a grouped two-letter word 25 mm wide
        let mut doc = document_with(vec![
            square(0.0, 0.0, 20.0),
            square(5.0, 5.0, 10.0),
            square(100.0, 0.0, 10.0),
            square(115.0, 0.0, 10.0),
        ]);
        let ids: Vec<_> = doc.vectors.keys().copied().collect();
        doc.vector_groups.insert(ids[2], 3);
        doc.vector_groups.insert(ids[3], 3);
        doc.selection = ids.iter().copied().collect();
        let p = Params {
            mode: Mode::ScaleItemsIndividually,
            width: 50.0,
            height: 50.0,
            anchor: Anchor::BottomLeft,
            ..Params::default()
        };
        doc.apply(&SetSize::run(&doc, &p).unwrap()).unwrap();
        let width = |i: usize| doc.vectors[&ids[i]].bounds().size().x;
        assert!((width(0) - 50.0).abs() < 1e-9, "the part is 50 wide");
        assert!((width(1) - 25.0).abs() < 1e-9, "its hole grows with it");
        assert!(
            (width(2) - 20.0).abs() < 1e-9,
            "a letter grows with its word"
        );
        let word = doc.vectors[&ids[2]]
            .bounds()
            .union(doc.vectors[&ids[3]].bounds());
        assert!((word.size().x - 50.0).abs() < 1e-9, "the word is 50 wide");
    }

    #[test]
    fn items_one_by_one_by_a_typed_height_each_take_that_height() {
        use powerwhittle_core::geometry::Path;
        use powerwhittle_core::testing::document_with;
        let rect = |x: f64, w: f64, h: f64| {
            let corners = [(x, 0.0), (x + w, 0.0), (x + w, h), (x, h)];
            Path::polyline(&corners.map(|(x, y)| Point::new(x, y)), true)
        };
        // a wide one and a tall one, each given 30 mm high
        let mut doc = document_with(vec![rect(0.0, 40.0, 10.0), rect(100.0, 10.0, 20.0)]);
        doc.selection = doc.vectors.keys().copied().collect();
        let p = Params {
            mode: Mode::ScaleItemsIndividually,
            width: 1.0,
            height: 30.0,
            by_height: true,
            ..Params::default()
        };
        doc.apply(&SetSize::run(&doc, &p).unwrap()).unwrap();
        let sizes: Vec<Point> = doc.vectors.values().map(|v| v.bounds().size()).collect();
        assert!(
            (sizes[0] - Point::new(120.0, 30.0)).length() < 1e-9,
            "{sizes:?}"
        );
        assert!(
            (sizes[1] - Point::new(15.0, 30.0)).length() < 1e-9,
            "{sizes:?}"
        );
    }

    #[test]
    fn keeping_proportions_scales_both_sides_by_the_width_ratio() {
        let b = bounds(&Params {
            width: 107.5,
            ..Params::default()
        });
        assert!(
            (b.size() - Point::new(107.5, 57.5)).length() < 1e-6,
            "{b:?}"
        );
    }

    #[test]
    fn free_resize_sets_each_side() {
        let b = bounds(&Params {
            width: 100.0,
            height: 50.0,
            keep_proportions: false,
            ..Params::default()
        });
        assert!(
            (b.size() - Point::new(100.0, 50.0)).length() < 1e-6,
            "{b:?}"
        );
    }

    #[test]
    fn the_anchor_point_stays_put() {
        let before = sample_document().selection_bounds().unwrap();
        let p = Params {
            width: 50.0,
            anchor: Anchor::BottomLeft,
            ..Params::default()
        };
        assert!((bounds(&p).min - before.min).length() < 1e-6);
    }

    #[test]
    fn rejects_a_zero_width() {
        assert_eq!(
            powerwhittle_core::testing::after_err::<SetSize>(&Params {
                width: 0.0,
                ..Params::default()
            }),
            "Set width to more than 0."
        );
    }

    #[test]
    fn the_form_starts_from_the_selection_size() {
        let p = SetSize::initial_params(&sample_document());
        assert!(
            (p.width - 215.0).abs() < 1e-9 && (p.height - 115.0).abs() < 1e-9,
            "{p:?}"
        );
    }
}

#[cfg(test)]
mod component_tests {
    use super::*;
    use powerwhittle_core::geometry::Rect;
    use powerwhittle_core::testing::{domed, run_on, sample_document};

    #[test]
    fn sizes_a_selected_component_keeping_its_height() {
        let mut doc = domed();
        doc.selected_components = [EntityId(1)].into();
        let top = doc.components[&EntityId(1)].height_range().unwrap().1;
        let p = Params {
            width: 32.0,
            ..Params::default()
        };
        run_on::<SetSize>(&mut doc, &p);
        let k = &doc.components[&EntityId(1)];
        assert!((k.extent().size().x - 32.0).abs() < 0.3, "{:?}", k.extent());
        assert!((k.height_range().unwrap().1 - top).abs() < 0.2);
    }

    fn top(doc: &Document, id: u64) -> f64 {
        doc.components[&EntityId(id)].height_range().unwrap().1
    }

    /// The dome (16 mm across, about 8 mm high) and, beside it, `extra` with id 2; all of
    /// them selected.
    fn with(extra: Option<Component>) -> Document {
        let mut doc = domed();
        if let Some(k) = extra {
            let mut c = Change::builder(&doc);
            c.add_component(k);
            doc.apply(&c.finish()).unwrap();
        }
        doc.selected_components = doc.components.keys().copied().collect();
        doc
    }

    /// A flat-topped plaque `high` mm thick over `area`.
    fn plaque(area: Rect, high: f64) -> Component {
        Component::from_fn("plaque", Combine::Add, area, 0.5, |_| Some(high))
    }

    fn sized(doc: &mut Document, p: &Params) -> Change {
        let change = SetSize::run(doc, p).unwrap();
        doc.apply(&change).unwrap();
        change
    }

    #[test]
    fn params_saved_before_z_settings_keep_heights() {
        let mut json = serde_json::to_value(Params {
            width: 32.0,
            ..Params::default()
        })
        .unwrap();
        for key in ["scale_z", "z_height", "components"] {
            json.as_object_mut().unwrap().remove(key);
        }
        let p: Params = serde_json::from_value(json).unwrap();
        assert_eq!(p.scale_z, ScaleZ::KeepHeights);
        let mut doc = with(None);
        let before = top(&doc, 1);
        sized(&mut doc, &p);
        assert!((top(&doc, 1) - before).abs() < 0.2, "{}", top(&doc, 1));
    }

    #[test]
    fn auto_scale_z_scales_heights_by_the_linked_share() {
        let mut doc = with(None);
        let before = top(&doc, 1);
        sized(
            &mut doc,
            &Params {
                width: 32.0,
                scale_z: ScaleZ::AutoScaleZ,
                ..Params::default()
            },
        );
        let k = &doc.components[&EntityId(1)];
        assert!((k.extent().size().x - 32.0).abs() < 0.3, "{:?}", k.extent());
        assert!(
            (top(&doc, 1) - 2.0 * before).abs() < 0.2,
            "{}",
            top(&doc, 1)
        );
    }

    #[test]
    fn auto_scale_z_unlinked_takes_the_smaller_share() {
        let mut doc = with(None);
        let before = top(&doc, 1);
        let size = doc.components[&EntityId(1)].extent().size();
        sized(
            &mut doc,
            &Params {
                width: size.x * 2.0,
                height: size.y * 1.5,
                keep_proportions: false,
                scale_z: ScaleZ::AutoScaleZ,
                ..Params::default()
            },
        );
        assert!(
            (top(&doc, 1) - 1.5 * before).abs() < 0.2,
            "{}",
            top(&doc, 1)
        );
    }

    #[test]
    fn auto_scale_z_scales_base_height_and_tilt_too() {
        use powerwhittle_core::component::Tilt;
        use powerwhittle_core::params::Xy;
        let mut doc = with(None);
        let k = doc.components.get_mut(&EntityId(1)).unwrap();
        k.shaping.base_height = 2.0;
        k.shaping.tilt = Some(Tilt {
            pivot: Xy::new(12.0, 20.0),
            toward: Xy::new(28.0, 20.0),
            angle: 10.0,
        });
        let (lo, hi) = k.height_range().unwrap();
        sized(
            &mut doc,
            &Params {
                width: 32.0,
                anchor: Anchor::BottomLeft,
                scale_z: ScaleZ::AutoScaleZ,
                ..Params::default()
            },
        );
        let (lo2, hi2) = doc.components[&EntityId(1)].height_range().unwrap();
        assert!((lo2 - 2.0 * lo).abs() < 0.3, "{lo2} vs {lo}");
        assert!((hi2 - 2.0 * hi).abs() < 0.3, "{hi2} vs {hi}");
    }

    #[test]
    fn undo_restores_a_component_sized_in_z() {
        let original = with(None);
        let mut doc = original.clone();
        let change = sized(
            &mut doc,
            &Params {
                width: 32.0,
                scale_z: ScaleZ::AutoScaleZ,
                ..Params::default()
            },
        );
        assert_ne!(doc, original);
        doc.apply(&change.inverse()).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn keep_heights_ignores_a_typed_z_height() {
        let mut doc = with(None);
        let before = top(&doc, 1);
        sized(
            &mut doc,
            &Params {
                width: 32.0,
                z_height: 1.0,
                ..Params::default()
            },
        );
        assert!((top(&doc, 1) - before).abs() < 0.2, "{}", top(&doc, 1));
    }

    #[test]
    fn a_typed_z_height_sets_how_high_the_selection_reaches() {
        // the dome about 8 high beside a 2 mm plaque: the selection is made 4 high, so both
        // halve
        let mut doc = with(Some(plaque(
            Rect::new(Point::new(30.0, 0.0), Point::new(36.0, 6.0)),
            2.0,
        )));
        let before = top(&doc, 1);
        let size = doc.selection_bounds().unwrap().size();
        sized(
            &mut doc,
            &Params {
                width: size.x,
                height: size.y,
                scale_z: ScaleZ::SetZHeight,
                z_height: before / 2.0,
                ..Params::default()
            },
        );
        assert!(
            (top(&doc, 1) - before / 2.0).abs() < 1e-9,
            "{}",
            top(&doc, 1)
        );
        assert!((top(&doc, 2) - 1.0).abs() < 1e-9, "{}", top(&doc, 2));
        let k = &doc.components[&EntityId(1)];
        assert!((k.extent().size().x - 16.0).abs() < 0.3, "{:?}", k.extent());
    }

    #[test]
    fn items_one_by_one_each_take_the_typed_z_height_or_their_own_share() {
        let plate = || plaque(Rect::new(Point::new(30.0, 0.0), Point::new(36.0, 6.0)), 2.0);
        let mut doc = with(Some(plate()));
        sized(
            &mut doc,
            &Params {
                mode: Mode::ScaleItemsIndividually,
                width: 100.0,
                height: 100.0,
                percent: true,
                scale_z: ScaleZ::SetZHeight,
                z_height: 3.0,
                ..Params::default()
            },
        );
        assert!((top(&doc, 1) - 3.0).abs() < 1e-9, "{}", top(&doc, 1));
        assert!((top(&doc, 2) - 3.0).abs() < 1e-9, "{}", top(&doc, 2));
        // auto: the dome doubles across and so in height; the plaque likewise, on its own
        let mut doc = with(Some(plate()));
        let before = top(&doc, 1);
        sized(
            &mut doc,
            &Params {
                mode: Mode::ScaleItemsIndividually,
                width: 200.0,
                height: 200.0,
                percent: true,
                scale_z: ScaleZ::AutoScaleZ,
                ..Params::default()
            },
        );
        assert!(
            (top(&doc, 1) - 2.0 * before).abs() < 0.2,
            "{}",
            top(&doc, 1)
        );
        assert!((top(&doc, 2) - 4.0).abs() < 1e-9, "{}", top(&doc, 2));
    }

    #[test]
    fn a_flat_selection_has_no_height_to_set() {
        let mut doc = domed();
        let flat = plaque(Rect::new(Point::new(0.0, 0.0), Point::new(6.0, 6.0)), 0.0);
        let mut c = Change::builder(&doc);
        c.add_component(flat);
        doc.apply(&c.finish()).unwrap();
        doc.selected_components = [EntityId(2)].into();
        let p = Params {
            width: 6.0,
            height: 6.0,
            scale_z: ScaleZ::SetZHeight,
            z_height: 5.0,
            ..Params::default()
        };
        let err = SetSize::run(&doc, &p).unwrap_err().to_string();
        assert!(err.contains("no height"), "{err}");
    }

    #[test]
    fn a_multiplying_component_keeps_its_factors() {
        let mut doc = with(None);
        doc.components.get_mut(&EntityId(1)).unwrap().combine = Combine::Multiply;
        let before = top(&doc, 1);
        sized(
            &mut doc,
            &Params {
                width: 32.0,
                scale_z: ScaleZ::AutoScaleZ,
                ..Params::default()
            },
        );
        assert!((top(&doc, 1) - before).abs() < 0.2, "{}", top(&doc, 1));
    }

    #[test]
    fn a_rotary_solid_is_not_scaled_in_z() {
        use powerwhittle_core::glam::DVec3;
        let mut doc = with(None);
        doc.job.rotary = Some(
            serde_json::from_value(serde_json::json!({ "diameter": 40.0, "along": "x" })).unwrap(),
        );
        let solid = [[DVec3::ZERO, DVec3::X, DVec3::Y]];
        doc.components
            .get_mut(&EntityId(1))
            .unwrap()
            .set_solid(&solid);
        let size = doc.components[&EntityId(1)].extent().size();
        let p = Params {
            width: size.x,
            height: size.y,
            scale_z: ScaleZ::SetZHeight,
            z_height: 2.0,
            ..Params::default()
        };
        let err = SetSize::run(&doc, &p).unwrap_err().to_string();
        assert!(err.contains("Orientate 3D Model"), "{err}");
    }

    #[test]
    fn vectors_only_selections_are_unaffected_by_z() {
        let doc = sample_document();
        let p = Params {
            width: 150.0,
            ..Params::default()
        };
        let plain = SetSize::run(&doc, &p).unwrap();
        for scale_z in [ScaleZ::AutoScaleZ, ScaleZ::SetZHeight] {
            let z = Params {
                scale_z,
                z_height: 3.0,
                ..p.clone()
            };
            assert_eq!(SetSize::run(&doc, &z).unwrap(), plain, "{scale_z:?}");
        }
    }

    #[test]
    fn the_form_starts_from_the_components_height() {
        let doc = with(None);
        let p = SetSize::initial_params(&doc);
        assert!(p.components);
        assert!((p.z_height - top(&doc, 1)).abs() < 1e-9, "{p:?}");
        let p = SetSize::initial_params(&sample_document());
        assert!(!p.components, "{p:?}");
    }
}

//! Blend: a component's join with the model under it rounded over a radius.

use powerwhittle_core::Change;
use powerwhittle_core::component::{Combine, Component, model};
use powerwhittle_core::document::{Document, Job};
use powerwhittle_core::geometry::{Point, Rect};

fn area(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
    Rect::new(Point::new(x0, y0), Point::new(x1, y1))
}

const MODES: [Combine; 5] = [
    Combine::Add,
    Combine::Subtract,
    Combine::Merge,
    Combine::Low,
    Combine::Multiply,
];

#[test]
#[expect(
    clippy::float_cmp,
    reason = "no blend must give exactly today's heights"
)]
fn no_blend_is_exactly_the_hard_join() {
    for mode in MODES {
        for (under, height) in [(0.0, 3.0), (5.0, 5.0), (7.25, 2.5), (-1.0, 4.0)] {
            assert_eq!(
                mode.blended(under, height, 0.0),
                mode.apply(under, height),
                "{mode:?} {under} {height}"
            );
        }
    }
}

#[test]
#[expect(
    clippy::float_cmp,
    reason = "modes without a blend are unchanged exactly"
)]
fn only_merge_and_low_blend() {
    for mode in [Combine::Add, Combine::Subtract, Combine::Multiply] {
        assert_eq!(
            mode.blended(5.0, 5.0, 4.0),
            mode.apply(5.0, 5.0),
            "{mode:?}"
        );
    }
}

#[test]
fn a_blended_merge_stays_within_a_quarter_radius_above_the_higher() {
    let k = 4.0;
    let mut height = 2.0;
    while height <= 8.0 {
        let hard = Combine::Merge.apply(5.0, height);
        let soft = Combine::Merge.blended(5.0, height, k);
        assert!(soft >= hard - 1e-12, "never below: {height}");
        assert!(
            soft <= hard + k / 4.0 + 1e-12,
            "at most k/4 above: {height}"
        );
        let low_hard = Combine::Low.apply(5.0, height);
        let low_soft = Combine::Low.blended(5.0, height, k);
        assert!(low_soft <= low_hard + 1e-12 && low_soft >= low_hard - k / 4.0 - 1e-12);
        height += 0.01;
    }
    assert!(
        (Combine::Merge.blended(5.0, 5.0, k) - (5.0 + k / 4.0)).abs() < 1e-12,
        "the most at the crossover"
    );
}

#[test]
fn a_blended_merge_has_no_step_across_the_crossover() {
    let k = 3.0;
    let step = 1e-3;
    let mut last = Combine::Merge.blended(5.0, 1.0, k);
    let mut height = 1.0 + step;
    while height < 9.0 {
        let now = Combine::Merge.blended(5.0, height, k);
        // the slope is at most 1, so a step this small moves it no more than the step
        assert!((now - last).abs() <= step + 1e-9, "jump at {height}");
        last = now;
        height += step;
    }
}

fn job_with(components: Vec<Component>) -> Document {
    let mut doc = Document {
        job: Job {
            width: 20.0,
            height: 20.0,
            ..Job::default()
        },
        ..Document::default()
    };
    let mut c = Change::builder(&doc);
    for k in components {
        c.add_component(k);
    }
    let change = c.finish();
    doc.apply(&change).unwrap();
    doc
}

#[test]
fn the_model_rounds_a_merge_with_a_blend_where_the_two_meet() {
    let base = Component::from_fn(
        "base",
        Combine::Add,
        area(0.0, 0.0, 20.0, 20.0),
        1.0,
        |_| Some(5.0),
    );
    let hard = Component::from_fn(
        "top",
        Combine::Merge,
        area(0.0, 0.0, 20.0, 20.0),
        1.0,
        |p| Some(p.x / 2.0),
    );
    let soft = Component {
        blend: 4.0,
        ..hard.clone()
    };
    let before = model(&job_with(vec![base.clone(), hard]), 20);
    let after = model(&job_with(vec![base, soft]), 20);
    // the cell centred on x = 10.5 has the ramp at 5.25, just over the base
    let at = |m: &powerwhittle_core::simulation::Material| m.heights[10 * m.columns + 10];
    assert!((at(&before) - 5.25).abs() < 1e-9);
    assert!(at(&after) > at(&before) + 0.5, "rounded up where they meet");
    // far from the crossover nothing changes
    let far = |m: &powerwhittle_core::simulation::Material| m.heights[10 * m.columns + 19];
    assert!((far(&after) - far(&before)).abs() < 1e-9);
}

#[test]
fn a_component_saved_before_blend_loads_with_none() {
    let k = Component::from_fn("old", Combine::Merge, area(0.0, 0.0, 2.0, 2.0), 1.0, |_| {
        Some(1.0)
    });
    let mut json = serde_json::to_value(&k).unwrap();
    json.as_object_mut().unwrap().remove("blend");
    let back: Component = serde_json::from_value(json).unwrap();
    assert!(back.blend.abs() < f64::EPSILON);
}

//! Shapes made of distance fields, read as heights from above.

use glam::DVec3;
use powerwhittle_core::geometry::Point;
use powerwhittle_core::sdf::{Kind, Node, Op, Primitive};

fn sphere(x: f64, y: f64, z: f64, radius: f64) -> Node {
    Node::shape(Primitive {
        radius,
        ..Primitive::new(Kind::Sphere, DVec3::new(x, y, z))
    })
}

fn near(a: f64, b: f64, within: f64) -> bool {
    (a - b).abs() <= within
}

#[test]
fn a_sphere_is_its_radius_high_over_its_centre() {
    let s = sphere(0.0, 0.0, 0.0, 10.0);
    let h = s.height_at(Point::new(0.0, 0.0), 0.01).unwrap();
    assert!(near(h, 10.0, 0.01), "{h}");
    // off centre it follows the sphere: sqrt(100 - 36) = 8
    let h = s.height_at(Point::new(6.0, 0.0), 0.01).unwrap();
    assert!(near(h, 8.0, 0.02), "{h}");
}

#[test]
fn a_ray_that_misses_gives_no_height() {
    let s = sphere(0.0, 0.0, 0.0, 10.0);
    assert!(s.height_at(Point::new(11.0, 0.0), 0.01).is_none());
}

#[test]
fn a_smooth_union_fills_the_gap_between_two_spheres() {
    let (a, b) = (sphere(-11.0, 0.0, 0.0, 10.0), sphere(11.0, 0.0, 0.0, 10.0));
    let hard = Node::join(Op::Union, 0.0, a.clone(), b.clone());
    assert!(
        hard.height_at(Point::ZERO, 0.01).is_none(),
        "a gap between them"
    );
    let soft = Node::join(Op::Union, 8.0, a, b);
    let h = soft
        .height_at(Point::ZERO, 0.01)
        .expect("blended across the gap");
    assert!(h > 1.0, "{h}");
}

#[test]
fn subtracting_a_sphere_dents_a_box() {
    let slab = Node::shape(Primitive {
        width: 40.0,
        depth: 40.0,
        height: 10.0,
        ..Primitive::new(Kind::RoundedBox, DVec3::new(0.0, 0.0, 5.0))
    });
    let ball = sphere(0.0, 0.0, 12.0, 5.0);
    let dented = Node::join(Op::Subtract, 0.0, slab.clone(), ball);
    let top = slab.height_at(Point::new(0.0, 0.0), 0.01).unwrap();
    let dent = dented.height_at(Point::new(0.0, 0.0), 0.01).unwrap();
    assert!(near(top, 10.0, 0.02), "{top}");
    // the ball's bottom is at 7, so the dent goes down 3
    assert!(near(dent, 7.0, 0.05), "{dent}");
    let aside = dented.height_at(Point::new(15.0, 0.0), 0.01).unwrap();
    assert!(near(aside, 10.0, 0.02), "untouched away from it: {aside}");
}

#[test]
fn intersect_keeps_only_the_overlap() {
    let a = sphere(-5.0, 0.0, 0.0, 10.0);
    let b = sphere(5.0, 0.0, 0.0, 10.0);
    let both = Node::join(Op::Intersect, 0.0, a, b);
    assert!(both.height_at(Point::new(-12.0, 0.0), 0.01).is_none());
    let h = both.height_at(Point::ZERO, 0.01).unwrap();
    // sqrt(100 - 25)
    assert!(near(h, 75f64.sqrt(), 0.02), "{h}");
}

#[test]
fn every_kind_stands_its_height_over_its_middle() {
    let at = DVec3::ZERO;
    let cases = [
        (
            Primitive {
                radius: 5.0,
                height: 8.0,
                ..Primitive::new(Kind::Cylinder, at)
            },
            4.0,
        ),
        (
            Primitive {
                radius: 3.0,
                width: 20.0,
                ..Primitive::new(Kind::Capsule, at)
            },
            3.0,
        ),
        (
            Primitive {
                radius: 10.0,
                round: 2.0,
                ..Primitive::new(Kind::Torus, at)
            },
            f64::NAN,
        ),
        (
            Primitive {
                radius: 6.0,
                height: 9.0,
                ..Primitive::new(Kind::Cone, at)
            },
            9.0,
        ),
    ];
    for (shape, want) in cases {
        let kind = shape.kind;
        let h = Node::shape(shape).height_at(Point::ZERO, 0.01);
        if want.is_nan() {
            assert!(h.is_none(), "{kind:?}: a ring is empty in the middle");
        } else {
            assert!(near(h.unwrap(), want, 0.03), "{kind:?}: {h:?}");
        }
    }
    let torus = Node::shape(Primitive {
        radius: 10.0,
        round: 2.0,
        ..Primitive::new(Kind::Torus, at)
    });
    assert!(near(
        torus.height_at(Point::new(10.0, 0.0), 0.01).unwrap(),
        2.0,
        0.03
    ));
}

#[test]
fn an_extrude_rises_over_its_outline_with_a_rounded_top_edge() {
    let square = vec![
        Point::new(-10.0, -10.0),
        Point::new(10.0, -10.0),
        Point::new(10.0, 10.0),
        Point::new(-10.0, 10.0),
    ];
    let e = Node::shape(Primitive {
        height: 6.0,
        round: 2.0,
        outline: square,
        ..Primitive::new(Kind::Extrude, DVec3::ZERO)
    });
    assert!(near(e.height_at(Point::ZERO, 0.01).unwrap(), 6.0, 0.02));
    let edge = e.height_at(Point::new(9.9, 0.0), 0.01).unwrap();
    assert!(edge < 5.0, "rounded over at the edge: {edge}");
    assert!(e.height_at(Point::new(11.0, 0.0), 0.01).is_none());
}

#[test]
fn turning_a_box_about_z_turns_its_footprint() {
    let bar = Primitive {
        width: 30.0,
        depth: 4.0,
        height: 4.0,
        ..Primitive::new(Kind::RoundedBox, DVec3::ZERO)
    };
    let along = Node::shape(bar.clone());
    let turned = Node::shape(Primitive { turn: 90.0, ..bar });
    let p = Point::new(0.0, 12.0);
    assert!(along.height_at(p, 0.01).is_none());
    assert!(turned.height_at(p, 0.01).is_some());
}

#[test]
fn mirror_copies_a_shape_across_the_line() {
    let s = Node::mirror_x(0.0, sphere(10.0, 0.0, 0.0, 3.0));
    assert!(near(
        s.height_at(Point::new(-10.0, 0.0), 0.01).unwrap(),
        3.0,
        0.02
    ));
    let s = Node::mirror_y(5.0, sphere(0.0, 10.0, 0.0, 3.0));
    assert!(s.height_at(Point::new(0.0, 0.0), 0.01).is_some());
}

#[test]
fn the_grid_covers_the_shape_and_is_empty_round_it() {
    let s = sphere(50.0, 50.0, 0.0, 10.0);
    let (area, heights, columns) = s.heights(1.0, 1_000_000).unwrap();
    assert!(area.min.x <= 40.0 && area.max.x >= 60.0);
    let rows = heights.len() / columns;
    assert!(
        heights[0].is_nan(),
        "a corner of the box is outside the ball"
    );
    let middle = heights[(rows / 2) * columns + columns / 2];
    assert!(middle > 9.0, "{middle}");
}

#[test]
fn too_many_cells_is_refused() {
    let s = sphere(0.0, 0.0, 0.0, 100.0);
    assert!(s.heights(0.01, 1000).is_err());
}

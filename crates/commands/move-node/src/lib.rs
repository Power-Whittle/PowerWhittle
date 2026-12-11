//! Move Node: the node under the point is dragged to a new place. Move Handle: a Bézier
//! span's handle is dragged to bend the span. Move Span: a span is grabbed and dragged to
//! reshape it.

use powerwhittle_core::document::Document;
use powerwhittle_core::nodes::{self, NodeAt};
use powerwhittle_core::params::Xy;
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// The node to move
    pub from: NodeAt,
    /// Where it goes
    pub to: Xy,
}

pub struct MoveNode;

impl Command for MoveNode {
    const ID: &'static str = "move_node";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Move Node",
            group: "Node Editing",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let path = p.from.path(doc)?;
        let k = p.from.node(path)?;
        let mut c = Change::builder(doc);
        c.replace(p.from.vector, nodes::move_node(path, k, p.to.into()));
        Ok(c.finish())
    }
}

/// Move Handle's settings: which handle, and where it goes.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct HandleParams {
    /// The handle to move: the one of `vector` nearest `at`, within `reach`
    pub from: NodeAt,
    /// Where it goes
    pub to: Xy,
    /// Move only this side (Alt held while dragging): the handle across the node stays put,
    /// so a smooth point becomes a corner
    #[serde(default)]
    pub alone: bool,
}

pub struct MoveHandle;

impl Command for MoveHandle {
    const ID: &'static str = "move_handle";
    type Params = HandleParams;

    fn meta() -> Meta {
        Meta {
            label: "Move Handle",
            group: "Node Editing",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &HandleParams) -> Result<Change, CommandError> {
        let path = p.from.path(doc)?;
        let h = nodes::handle_near(path, p.from.at.into(), p.from.reach).ok_or_else(|| {
            CommandError::Failed(
                "there is no handle there. Make the span a curve first: right-click it and \
                 pick Convert Span to Bezier"
                    .into(),
            )
        })?;
        let mut c = Change::builder(doc);
        c.replace(
            p.from.vector,
            if p.alone {
                nodes::move_handle_alone(path, h.span, h.second, p.to.into())
            } else {
                nodes::move_handle(path, h.span, h.second, p.to.into())
            },
        );
        Ok(c.finish())
    }
}

/// Move Span's settings: which span, where it was grabbed, and where that point goes.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct SpanParams {
    /// The span to reshape: the one of `vector` nearest `at` (where it was grabbed), within
    /// `reach`
    pub from: NodeAt,
    /// Where the grabbed point goes
    pub to: Xy,
    /// Leave the handles across the span's nodes where they are (Keep Bezier Tangency off, or
    /// Alt held while dragging), so a smooth point at its ends becomes a corner
    #[serde(default)]
    pub alone: bool,
}

pub struct MoveSpan;

impl Command for MoveSpan {
    const ID: &'static str = "move_span";
    type Params = SpanParams;

    fn meta() -> Meta {
        Meta {
            label: "Move Span",
            group: "Node Editing",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &SpanParams) -> Result<Change, CommandError> {
        let path = p.from.path(doc)?;
        let k = p.from.span(path)?;
        let (grab, to) = (p.from.at.into(), p.to.into());
        let mut c = Change::builder(doc);
        c.replace(
            p.from.vector,
            if p.alone {
                nodes::move_span_alone(path, k, grab, to)
            } else {
                nodes::move_span(path, k, grab, to)
            },
        );
        Ok(c.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::geometry::Point;
    use powerwhittle_core::testing::{run_on, sample_document};

    powerwhittle_core::contract_tests!(MoveNode);

    #[test]
    fn the_corner_moves() {
        let mut doc = sample_document();
        let p = Params {
            to: Xy::new(5.0, 5.0),
            ..Params::default()
        };
        run_on::<MoveNode>(&mut doc, &p);
        assert_eq!(doc.vectors[&p.from.vector].start, Point::new(5.0, 5.0));
    }

    mod move_handle {
        use super::*;
        use powerwhittle_core::geometry::Segment;
        powerwhittle_core::contract_tests!(MoveHandle, curved_sample);

        /// The sample with its square's bottom side a Bézier, the first handle pulled in
        /// beside the corner, where the default settings point.
        fn curved_sample() -> Document {
            let mut doc = sample_document();
            let id = NodeAt::default().vector;
            let curved = nodes::span_to_bezier(&doc.vectors[&id], 0);
            let h = nodes::handles(&curved)[0];
            let near = nodes::move_handle(&curved, h.span, h.second, Point::new(10.0, 10.5));
            doc.vectors.insert(id, near);
            doc
        }

        #[test]
        fn a_handle_bends_its_span() {
            let mut doc = curved_sample();
            let id = NodeAt::default().vector;
            let h = nodes::handles(&doc.vectors[&id])[1];
            let p = HandleParams {
                from: NodeAt {
                    vector: id,
                    at: Xy::new(h.at.x, h.at.y),
                    reach: 1.0,
                },
                to: Xy::new(h.at.x, h.at.y - 6.0),
                alone: false,
            };
            run_on::<MoveHandle>(&mut doc, &p);
            let Segment::Cubic { c2, .. } = doc.vectors[&id].segments[0] else {
                panic!("still a Bézier");
            };
            assert_eq!(c2, Point::new(h.at.x, h.at.y - 6.0));
        }

        #[test]
        fn a_smooth_point_stays_smooth_unless_moved_alone() {
            // the square's corner at (30, 10) made smooth: its bottom and right sides curves
            let mut doc = sample_document();
            let id = NodeAt::default().vector;
            let smooth = nodes::smooth_node(&doc.vectors[&id], 1).unwrap();
            doc.vectors.insert(id, smooth);
            let corner = Point::new(30.0, 10.0);
            let at_corner = |doc: &Document| -> Vec<Point> {
                nodes::handles(&doc.vectors[&id])
                    .into_iter()
                    .filter(|h| h.node.distance(corner) < 1e-9)
                    .map(|h| h.at)
                    .collect()
            };
            let before = at_corner(&doc);
            for alone in [false, true] {
                let mut doc = doc.clone();
                let p = HandleParams {
                    from: NodeAt {
                        vector: id,
                        at: Xy::new(before[0].x, before[0].y),
                        reach: 0.5,
                    },
                    to: Xy::new(before[0].x, before[0].y - 5.0),
                    alone,
                };
                run_on::<MoveHandle>(&mut doc, &p);
                let after = at_corner(&doc);
                let (a, b) = (
                    (after[0] - corner).normalize(),
                    (after[1] - corner).normalize(),
                );
                if alone {
                    assert_eq!(after[1], before[1], "alone: the other stays put");
                } else {
                    assert!((a + b).length() < 1e-9, "kept in line: {a} {b}");
                }
            }
        }

        #[test]
        fn no_handle_there_says_how_to_get_one() {
            let doc = sample_document();
            let p = HandleParams::default();
            let Err(CommandError::Failed(why)) = MoveHandle::run(&doc, &p) else {
                panic!("a straight square has no handles");
            };
            assert!(why.contains("Convert Span to Bezier"), "{why}");
        }
    }

    mod move_span {
        use super::*;
        use powerwhittle_core::geometry::Segment;
        powerwhittle_core::contract_tests!(MoveSpan);

        /// The sample's square (10, 10) to (30, 30) with its bottom side a curve.
        fn curved_bottom() -> (Document, powerwhittle_core::document::EntityId) {
            let mut doc = sample_document();
            let id = NodeAt::default().vector;
            let curved = nodes::span_to_bezier(&doc.vectors[&id], 0);
            doc.vectors.insert(id, curved);
            (doc, id)
        }

        fn grab(id: powerwhittle_core::document::EntityId, x: f64, y: f64) -> NodeAt {
            NodeAt {
                vector: id,
                at: Xy::new(x, y),
                reach: 1.0,
            }
        }

        #[test]
        fn a_curve_bends_through_where_it_is_dropped() {
            let (mut doc, id) = curved_bottom();
            let corners = nodes::nodes(&doc.vectors[&id]);
            let p = SpanParams {
                from: grab(id, 20.0, 10.0),
                to: Xy::new(20.0, 4.0),
                alone: false,
            };
            run_on::<MoveSpan>(&mut doc, &p);
            let path = &doc.vectors[&id];
            assert_eq!(nodes::nodes(path), corners, "the corners stay");
            let (_, on) = nodes::nearest_on_span(path, 0, Point::new(20.0, 4.0));
            assert!(on.distance(Point::new(20.0, 4.0)) < 1e-3, "{on}");
        }

        #[test]
        fn a_straight_side_moves_whole() {
            let mut doc = sample_document();
            let id = NodeAt::default().vector;
            let p = SpanParams {
                from: grab(id, 20.0, 10.0),
                to: Xy::new(20.0, 6.0),
                alone: false,
            };
            run_on::<MoveSpan>(&mut doc, &p);
            let path = &doc.vectors[&id];
            assert_eq!(path.start, Point::new(10.0, 6.0));
            assert_eq!(
                path.segments[0],
                Segment::Line {
                    to: Point::new(30.0, 6.0)
                }
            );
            assert_eq!(nodes::nodes(path)[2], Point::new(30.0, 30.0));
        }

        #[test]
        fn no_span_there_says_where_to_press() {
            let doc = sample_document();
            let p = SpanParams {
                from: grab(NodeAt::default().vector, 20.0, 20.0),
                ..SpanParams::default()
            };
            let Err(CommandError::Failed(why)) = MoveSpan::run(&doc, &p) else {
                panic!("the square's middle is no span");
            };
            assert!(why.contains("span"), "{why}");
        }
    }
}

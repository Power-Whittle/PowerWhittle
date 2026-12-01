//! Insert Point: a new node on the span under the point, splitting it there.

use powerwhittle_core::document::Document;
use powerwhittle_core::nodes::{self, NodeAt};
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};

pub struct InsertPoint;

impl Command for InsertPoint {
    const ID: &'static str = "insert_point";
    type Params = NodeAt;

    fn meta() -> Meta {
        Meta {
            label: "Insert Point",
            group: "Node Editing",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &NodeAt) -> Result<Change, CommandError> {
        let path = p.path(doc)?;
        let split = nodes::insert_node(path, p.at.into(), p.reach).ok_or_else(|| {
            CommandError::Failed("there is no span there. Click on the vector's line".into())
        })?;
        let mut c = Change::builder(doc);
        c.replace(p.vector, split);
        Ok(c.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::geometry::Point;
    use powerwhittle_core::testing::{run_on, sample_document};

    powerwhittle_core::contract_tests!(InsertPoint);

    #[test]
    fn a_point_on_a_side_becomes_a_node() {
        let mut doc = sample_document();
        let p = NodeAt {
            at: powerwhittle_core::params::Xy::new(20.0, 10.3),
            ..NodeAt::default()
        };
        run_on::<InsertPoint>(&mut doc, &p);
        let n = nodes::nodes(&doc.vectors[&p.vector]);
        assert_eq!(n.len(), 5);
        assert_eq!(n[1], Point::new(20.0, 10.0));
    }
}

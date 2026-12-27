//! Send to Job: the plan put into the job as sheets. Each stock sheet becomes a sheet with its
//! saw pieces and CNC blanks drawn on a locked Saw layer, for reference; each CNC blank becomes
//! a sheet of its own with its parts on the CNC layer, ready for toolpaths. Every piece is a
//! named part. A piece taken from a shape is that shape, turned and moved into place; any other
//! piece is a rectangle. Sending again updates the sheets it made last time, keeping anything
//! else on them (toolpaths), and the whole send is one Undo step.

use super::plan::{Placement, Plan, Rect};
use powerwhittle_core::Change;
use powerwhittle_core::cut_list::CutList;
use powerwhittle_core::document::{
    Document, EntityId, Layer, LayerId, Sheet, SheetObjects, StoredVector,
};
use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_core::glam::{DAffine2, DVec2};
use powerwhittle_i18n::tr;
use std::collections::BTreeMap;

/// The two layers Send to Job draws on, told apart by what made them, not by their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Saw,
    Cnc,
}

impl Kind {
    fn key(self) -> &'static str {
        match self {
            Self::Saw => "saw",
            Self::Cnc => "cnc",
        }
    }

    fn name(self) -> String {
        match self {
            Self::Saw => tr!("clo-layer-saw"),
            Self::Cnc => tr!("clo-layer-cnc"),
        }
    }

    /// Whether `layer` is this one.
    pub fn is(self, layer: &Layer) -> bool {
        layer
            .made
            .as_ref()
            .is_some_and(|m| m["command"] == super::ADDON_ID && m["layer"] == self.key())
    }
}

/// One sheet to write: its name, size (mm, X by Y), material and thickness, and its parts.
struct Planned {
    name: String,
    length: f64,
    width: f64,
    material: String,
    thickness: f64,
    parts: Vec<Part>,
}

/// A part to draw: its outline(s), on which layer, and its part name.
struct Part {
    paths: Vec<Path>,
    kind: Kind,
    name: String,
}

/// The change Send to Job makes: the sheets written and the cut list remembering them.
pub fn send(doc: &Document, list: &CutList, plan: &Plan) -> Result<Change, String> {
    let planned = planned(doc, list, plan);
    let names: Vec<String> = planned.iter().map(|p| p.name.clone()).collect();
    let active = doc
        .sheets
        .get(doc.active_sheet)
        .map_or("", |s| s.name.as_str());
    if list.sent.iter().chain(&names).any(|n| n == active) {
        return Err(tr!("clo-send-switch-sheet", sheet = active.to_owned()));
    }
    let mut c = Change::builder(doc);
    let saw = layer(&mut c, Kind::Saw);
    let cnc = layer(&mut c, Kind::Cnc);
    let ours = |l: Option<LayerId>| l.is_some_and(|l| l == saw || l == cnc);
    // the sheets sent last time lose what was drawn on them; one left empty goes
    let mut sheets: Vec<Sheet> = Vec::new();
    let mut active_at = 0;
    for (i, sheet) in doc.sheets.iter().enumerate() {
        let mut sheet = sheet.clone();
        if list.sent.contains(&sheet.name) {
            for v in sheet.objects.vectors.values().filter(|v| ours(v.layer)) {
                if let Some(g) = v.group {
                    c.set_part_name(g, None);
                }
            }
            sheet.objects.vectors.retain(|_, v| !ours(v.layer));
            if sheet.objects.is_empty() && !names.contains(&sheet.name) {
                continue;
            }
        }
        if i == doc.active_sheet {
            active_at = sheets.len();
        }
        sheets.push(sheet);
    }
    for p in planned {
        let at = if let Some(at) = sheets.iter().position(|s| s.name == p.name) {
            at
        } else {
            let mut job = doc.job;
            (job.width, job.height) = (p.length, p.width);
            let mut sheet = Sheet::new(&p.name, job);
            if doc.job.double_sided.is_some() {
                sheet.objects.other_side = Some(Box::default());
            }
            sheets.push(sheet);
            sheets.len() - 1
        };
        let sheet = &mut sheets[at];
        (sheet.job.width, sheet.job.height) = (p.length, p.width);
        sheet.job.thickness = p.thickness;
        sheet.material = p.material;
        let origin = sheet.job.area().min;
        let to = DAffine2::from_translation(DVec2::new(origin.x, origin.y));
        draw(&mut c, &mut sheet.objects, &p.parts, to, (saw, cnc));
    }
    c.set_sheets(sheets, active_at);
    let mut kept = list.clone();
    kept.sent = names;
    kept.plan = Some(plan.clone());
    c.set_cut_list(kept);
    Ok(c.finish())
}

/// The layer `kind` draws on: the one made before, else a new one (the Saw layer locked).
fn layer(c: &mut powerwhittle_core::ChangeBuilder<'_>, kind: Kind) -> LayerId {
    if let Some(l) = c.layers().iter().find(|l| kind.is(l)) {
        return l.id;
    }
    let id = c.add_layer(&kind.name());
    let mut layer = c
        .layers()
        .iter()
        .find(|l| l.id == id)
        .cloned()
        .expect("just added");
    layer.locked = kind == Kind::Saw;
    layer.made = Some(serde_json::json!({ "command": super::ADDON_ID, "layer": kind.key() }));
    c.replace_layer(layer);
    id
}

/// Each part's outlines stored on the sheet, moved by `to`, grouped and named.
fn draw(
    c: &mut powerwhittle_core::ChangeBuilder<'_>,
    objects: &mut SheetObjects,
    parts: &[Part],
    to: DAffine2,
    (saw, cnc): (LayerId, LayerId),
) {
    for part in parts {
        let group = c.next_group();
        c.set_part_name(group, Some(part.name.clone()));
        let layer = match part.kind {
            Kind::Saw => saw,
            Kind::Cnc => cnc,
        };
        for path in &part.paths {
            let key = c.fresh_id();
            objects.vectors.insert(
                key,
                StoredVector {
                    path: path.transformed(&to),
                    layer: Some(layer),
                    group: Some(group),
                },
            );
        }
    }
}

/// What each sheet of the plan becomes, stock sheets first, each followed by its blanks.
fn planned(doc: &Document, list: &CutList, plan: &Plan) -> Vec<Planned> {
    let shapes = shapes(doc, list);
    let names = super::window::piece_names(list);
    let mut out = Vec::new();
    for sheet in &plan.sheets {
        let stock = list.stock.iter().find(|s| s.id == sheet.stock);
        let (material, thickness) = stock.map_or((String::new(), doc.job.thickness), |s| {
            (s.material.clone(), s.thickness)
        });
        let what = stock.map_or_else(String::new, |s| {
            super::window::stock_title(s, doc.job.units)
        });
        let mut parts: Vec<Part> = sheet
            .pieces
            .iter()
            .map(|p| Part {
                paths: vec![rectangle(&p.at)],
                kind: Kind::Saw,
                name: super::diagram::title(&names, p),
            })
            .collect();
        // a slab's edge, for reference on the Saw layer
        if let Some(s) = stock.filter(|s| s.outline.len() >= 3) {
            let points: Vec<Point> = s.outline.iter().map(|[x, y]| Point::new(*x, *y)).collect();
            parts.push(Part {
                paths: vec![Path::polyline(&points, true)],
                kind: Kind::Saw,
                name: tr!("clo-slab-edge"),
            });
        }
        parts.extend(sheet.blanks.iter().map(|b| Part {
            paths: vec![rectangle(&b.at)],
            kind: Kind::Saw,
            name: tr!("clo-blank-label", label = b.label.clone()),
        }));
        out.push(Planned {
            name: tr!("clo-sent-sheet", number = sheet.number, stock = what),
            length: sheet.size.length,
            width: sheet.size.width,
            material: material.clone(),
            thickness,
            parts,
        });
        for b in &sheet.blanks {
            out.push(Planned {
                name: tr!("clo-sent-blank", label = b.label.clone()),
                length: b.at.length,
                width: b.at.width,
                material: material.clone(),
                thickness,
                parts: b
                    .parts
                    .iter()
                    .map(|p| Part {
                        paths: cnc_part(p, shapes.get(&p.piece)),
                        kind: Kind::Cnc,
                        name: super::diagram::title(&names, p),
                    })
                    .collect(),
            });
        }
    }
    out
}

/// The outlines of each piece taken from a shape still in the drawing, by piece id.
fn shapes(doc: &Document, list: &CutList) -> BTreeMap<String, Vec<Path>> {
    let ids: Vec<EntityId> = doc.vectors.keys().copied().collect();
    let clusters = fmt_cut_list::clusters(doc, &ids);
    list.pieces
        .iter()
        .filter_map(|p| {
            let shape = EntityId(p.shape?);
            let (members, _) = clusters.iter().find(|(m, _)| m.contains(&shape))?;
            let paths = members.iter().filter_map(|id| doc.vectors.get(id).cloned());
            Some((p.id.clone(), paths.collect()))
        })
        .collect()
}

/// A CNC part: its shape turned so its length runs the way the plan placed it, centered in its
/// place; a rectangle when it has no shape.
fn cnc_part(p: &Placement, shape: Option<&Vec<Path>>) -> Vec<Path> {
    let Some(paths) = shape.filter(|s| !s.is_empty()) else {
        return vec![rectangle(&p.at)];
    };
    let bounds = paths
        .iter()
        .map(Path::bounds)
        .reduce(powerwhittle_core::geometry::Rect::union)
        .expect("not empty");
    let size = bounds.size();
    // a piece's length is its longer side; along X unless the plan turned it
    let length_on_x = size.x >= size.y;
    let turn = if length_on_x == p.turned {
        std::f64::consts::FRAC_PI_2
    } else {
        0.0
    };
    let from = bounds.center();
    let at = DVec2::new(p.at.x + p.at.length / 2.0, p.at.y + p.at.width / 2.0);
    let t = DAffine2::from_translation(at)
        * DAffine2::from_angle(turn)
        * DAffine2::from_translation(-DVec2::new(from.x, from.y));
    paths.iter().map(|path| path.transformed(&t)).collect()
}

fn rectangle(r: &Rect) -> Path {
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.length, r.y + r.width);
    Path::polyline(
        &[
            Point::new(x0, y0),
            Point::new(x1, y0),
            Point::new(x1, y1),
            Point::new(x0, y1),
        ],
        true,
    )
}

#[cfg(test)]
#[path = "send_tests.rs"]
mod tests;

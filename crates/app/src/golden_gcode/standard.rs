//! The standard parts: plain jobs that use each kind of toolpath once, built here in code so
//! anyone can see what is in them and make them again. They were never cut. Their G-code on
//! file is what the code made when they were added, read through by eye, so a change to it
//! means a change to what PowerWhittle sends the machine, to be looked at before it is
//! accepted. Run `cargo nextest run -p powerwhittle --run-ignored only -E
//! 'test(make_the_standard_parts)'` to build them again, then `GOLDEN_GCODE_UPDATE=1` to
//! write their G-code.

use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point};
use serde_json::{Value, json};

/// The stock: 300 × 200 mm, 20 mm thick.
const STOCK: (f64, f64, f64) = (300.0, 200.0, 20.0);

pub(super) fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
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

pub(super) fn star(cx: f64, cy: f64, outer: f64, inner: f64, points: u32) -> Path {
    let corners: Vec<Point> = (0..points * 2)
        .map(|i| {
            let r = if i % 2 == 0 { outer } else { inner };
            let a = std::f64::consts::PI * f64::from(i) / f64::from(points)
                + std::f64::consts::FRAC_PI_2;
            Point::new(cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    Path::polyline(&corners, true)
}

/// A job being built: shapes added, then toolpaths made from them.
pub(super) struct Builder {
    pub(super) doc: Document,
    pub(super) problems: Vec<String>,
}

impl Builder {
    pub(super) fn new() -> Self {
        let mut doc = Document::default();
        doc.job.width = STOCK.0;
        doc.job.height = STOCK.1;
        doc.job.thickness = STOCK.2;
        Self {
            doc,
            problems: vec![],
        }
    }

    pub(super) fn shape(&mut self, path: Path) -> EntityId {
        let id = self.doc.next_id();
        self.doc.vectors.insert(id, path);
        id
    }

    /// Runs toolpath command `id` on `shapes` with its default settings and `changes` over
    /// them; notes a refusal or a toolpath with no moves.
    pub(super) fn toolpath(&mut self, id: &str, shapes: &[EntityId], changes: Value) {
        let registry = crate::commands::registry();
        let Some(command) = registry.get(id) else {
            self.problems.push(format!("{id}: no such command"));
            return;
        };
        let mut params = command.default_params();
        merge(&mut params, changes);
        self.doc.selection = shapes.iter().copied().collect();
        let before: Vec<EntityId> = self.doc.toolpaths.keys().copied().collect();
        match command
            .run_json(&self.doc, &params)
            .map_err(|e| format!("{e}"))
            .and_then(|change| self.doc.apply(&change).map_err(|e| format!("{e:?}")))
        {
            Ok(()) => {
                let made: Vec<_> = self
                    .doc
                    .toolpaths
                    .iter()
                    .filter(|(k, _)| !before.contains(k))
                    .collect();
                if made.is_empty() || made.iter().all(|(_, t)| t.moves.is_empty()) {
                    self.problems.push(format!("{id}: made no moves"));
                }
            }
            Err(e) => self.problems.push(format!("{id}: {e}")),
        }
    }

    fn save(mut self, folder: &str, post: &str) {
        self.doc.selection.clear();
        // the check works every toolpath out again, so the moves would only make the file big
        for t in self.doc.toolpaths.values_mut() {
            t.moves.clear();
        }
        assert!(self.problems.is_empty(), "{:#?}", self.problems);
        let dir = super::golden_dir().join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(format!("{folder}.pwjob")),
            powerwhittle_core::file::save_job(&self.doc),
        )
        .unwrap();
        std::fs::write(dir.join("post.txt"), format!("{post}\n")).unwrap();
    }
}

/// `changes` written over `params`, key by key, into objects.
fn merge(params: &mut Value, changes: Value) {
    match (params, changes) {
        (Value::Object(to), Value::Object(from)) => {
            for (key, value) in from {
                merge(to.entry(key).or_insert(Value::Null), value);
            }
        }
        (to, from) => *to = from,
    }
}

/// The flat part: every 2D and 2.5D toolpath a router cuts with, through a post with bit
/// changes and arcs.
fn flat_part() -> Builder {
    let mut b = Builder::new();

    let cut_out = b.shape(rect(10.0, 10.0, 60.0, 60.0));
    b.toolpath(
        "profile_toolpath",
        &[cut_out],
        json!({"name": "Cut out, tabs, ramp, lead", "depth": 20.0, "through": true,
               "tabs": "flat", "ramp": "smooth", "lead": "circular"}),
    );
    let hole = b.shape(Path::circle(Point::new(35.0, 90.0), 12.0));
    b.toolpath(
        "profile_toolpath",
        &[hole],
        json!({"name": "Hole, inside", "depth": 5.0, "side": "inside"}),
    );

    let offset = b.shape(rect(80.0, 10.0, 130.0, 50.0));
    b.toolpath(
        "pocket_toolpath",
        &[offset],
        json!({"name": "Pocket, offset", "depth": 5.0}),
    );
    let raster = b.shape(Path::circle(Point::new(160.0, 30.0), 20.0));
    b.toolpath(
        "pocket_toolpath",
        &[raster],
        json!({"name": "Pocket, raster", "depth": 4.0, "strategy": "raster", "raster_angle": 30.0}),
    );
    let adaptive = b.shape(rect(195.0, 10.0, 245.0, 50.0));
    b.toolpath(
        "pocket_toolpath",
        &[adaptive],
        json!({"name": "Pocket, adaptive", "depth": 6.0, "strategy": "adaptive"}),
    );

    let holes: Vec<EntityId> = (0..3)
        .map(|i| {
            b.shape(Path::circle(
                Point::new(265.0, 15.0 + 15.0 * f64::from(i)),
                3.0,
            ))
        })
        .collect();
    b.toolpath(
        "drilling_toolpath",
        &holes,
        json!({"name": "Drilling", "depth": 8.0}),
    );

    let carve = b.shape(star(90.0, 90.0, 18.0, 8.0, 5));
    b.toolpath(
        "vcarve_engrave_toolpath",
        &[carve],
        json!({"name": "V-Carve"}),
    );

    let engrave = b.shape(Path::polyline(
        &[
            Point::new(125.0, 75.0),
            Point::new(155.0, 75.0),
            Point::new(140.0, 100.0),
        ],
        true,
    ));
    b.toolpath(
        "quick_engrave_toolpath",
        &[engrave],
        json!({"name": "Quick Engrave"}),
    );

    let flute = b.shape(Path::polyline(
        &[Point::new(175.0, 70.0), Point::new(175.0, 110.0)],
        false,
    ));
    b.toolpath("fluting_toolpath", &[flute], json!({"name": "Fluting"}));

    let prism = b.shape(rect(195.0, 70.0, 235.0, 100.0));
    b.toolpath("prism_toolpath", &[prism], json!({"name": "Prism"}));

    let chamfer = b.shape(rect(250.0, 70.0, 285.0, 100.0));
    b.toolpath("chamfer_toolpath", &[chamfer], json!({"name": "Chamfer"}));

    let key = b.shape(Path::circle(Point::new(20.0, 140.0), 2.0));
    b.toolpath("keyhole_toolpath", &[key], json!({"name": "Keyhole"}));

    let thread = b.shape(Path::circle(Point::new(70.0, 150.0), 10.0));
    b.toolpath(
        "thread_milling_toolpath",
        &[thread],
        json!({"name": "Thread Milling", "max_depth": 10.0}),
    );

    let inlay = b.shape(Path::circle(Point::new(115.0, 150.0), 15.0));
    b.toolpath("inlay_toolpath", &[inlay], json!({"name": "Inlay, male"}));

    let vinlay = b.shape(star(165.0, 150.0, 18.0, 9.0, 4));
    b.toolpath(
        "vcarve_inlay_toolpath",
        &[vinlay],
        json!({"name": "V-Carve Inlay"}),
    );

    let texture = b.shape(rect(200.0, 120.0, 285.0, 185.0));
    b.toolpath("texture_toolpath", &[texture], json!({"name": "Texture"}));

    b.toolpath(
        "surfacing_toolpath",
        &[],
        json!({"name": "Surfacing", "depth": 0.25}),
    );
    b
}

/// The features part: what the flat part leaves at its defaults. Tabs every way they are
/// placed and spaced, ramps, entries, leads, trochoidal moves, passes and a keep-out zone the
/// cuts are clipped around.
fn features_part() -> Builder {
    let mut b = Builder::new();
    let tabs = |kind: &str, spacing: &str, placement: &str| {
        json!({"depth": 20.0, "through": true, "tabs": kind,
               "tab": {"spacing": spacing, "placement": placement, "number": 3, "distance": 60.0}})
    };
    let row = [
        (
            "Tabs, flat, by number",
            tabs("flat", "constant_number", "evenly"),
        ),
        (
            "Tabs, ramped, automatic",
            tabs("ramped", "automatic", "evenly"),
        ),
        (
            "Tabs, by distance",
            tabs("flat", "constant_distance", "evenly"),
        ),
        (
            "Tabs, at the start point",
            tabs("flat", "constant_number", "at_start"),
        ),
    ];
    for (i, (name, mut changes)) in row.into_iter().enumerate() {
        let x = 10.0 + 70.0 * f64::from(u32::try_from(i).unwrap());
        let shape = b.shape(rect(x, 10.0, x + 50.0, 50.0));
        merge(&mut changes, json!({"name": name}));
        b.toolpath("profile_toolpath", &[shape], changes);
    }
    let corners = b.shape(star(40.0, 95.0, 30.0, 14.0, 5));
    let mut changes = tabs("flat", "constant_number", "avoid_corners");
    merge(
        &mut changes,
        json!({"name": "Tabs, kept off corners", "tab": {"number": 5}}),
    );
    b.toolpath("profile_toolpath", &[corners], changes);

    let zigzag = b.shape(rect(90.0, 70.0, 140.0, 115.0));
    b.toolpath(
        "profile_toolpath",
        &[zigzag],
        json!({"name": "Ramp, zigzag; lead, straight", "depth": 9.0, "ramp": "zig_zag",
               "lead": "straight", "leads": {"lead_out": true, "overcut": 2.0}}),
    );
    let spiral = b.shape(Path::circle(Point::new(180.0, 92.0), 22.0));
    b.toolpath(
        "profile_toolpath",
        &[spiral],
        json!({"name": "Ramp, spiral; inside", "depth": 9.0, "side": "inside", "ramp": "spiral"}),
    );
    let loops = b.shape(rect(225.0, 70.0, 285.0, 115.0));
    b.toolpath(
        "profile_toolpath",
        &[loops],
        json!({"name": "Profile, trochoidal", "depth": 6.0, "motion": "trochoidal",
               "loops": {"width": 30.0, "step": 10.0}}),
    );

    let helix = b.shape(rect(10.0, 135.0, 70.0, 190.0));
    b.toolpath(
        "pocket_toolpath",
        &[helix],
        json!({"name": "Pocket, helix entry", "depth": 9.0,
               "entry": {"mode": "helix", "helix_diameter": 50.0}}),
    );
    let zig = b.shape(Path::circle(Point::new(110.0, 162.0), 27.0));
    b.toolpath(
        "pocket_toolpath",
        &[zig],
        json!({"name": "Pocket, zigzag entry, raster", "depth": 9.0, "strategy": "raster",
               "entry": {"mode": "zig_zag"}}),
    );
    let troch = b.shape(rect(150.0, 135.0, 210.0, 190.0));
    b.toolpath(
        "pocket_toolpath",
        &[troch],
        json!({"name": "Pocket, trochoidal, ramped plunges", "depth": 6.0,
               "motion": "trochoidal", "ramp_plunge_moves": true}),
    );

    // a clamp over a pocket's corner: the pocket is cut round it
    let clamped = b.shape(rect(225.0, 135.0, 290.0, 190.0));
    b.doc
        .keep_out
        .push(powerwhittle_core::keep_out::KeepOutZone {
            name: "Clamp".into(),
            path: rect(265.0, 170.0, 300.0, 200.0),
            stands: 20.0,
        });
    b.doc.clip_keep_out = true;
    b.toolpath(
        "pocket_toolpath",
        &[clamped],
        json!({"name": "Pocket, round a clamp", "depth": 5.0}),
    );
    b
}

#[test]
#[ignore = "builds the standard parts' jobs; run by hand when they change"]
fn make_the_standard_parts() {
    flat_part().save("standard-flat", "mach3_arcs_mm.pp");
    features_part().save("standard-features", "grbl_arcs_mm.pp");
}

/// A picture of each standard part's stock once every toolpath has cut it, lit from the top
/// left, saved as its `preview.png`: what the G-code on file cuts, for a person to look over.
#[test]
#[ignore = "draws each standard part's preview.png; run by hand after a change"]
fn draw_the_standard_parts() {
    for part in super::parts() {
        if part.name.starts_with("standard-") {
            let doc = super::job_today(&part).unwrap();
            let folder = part.expected.parent().expect("a part's folder");
            draw(&doc).save(folder.join("preview.png")).unwrap();
        }
    }
}

#[expect(
    clippy::many_single_char_names,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a picture's pixels: x, y, z and r, g, b read best short, and each colour is clamped to 0–255 first"
)]
fn draw(doc: &Document) -> image::RgbImage {
    use powerwhittle_core::simulation::Material;
    let mut stock = Material::new(&doc.job, 1500);
    for t in doc.toolpaths.values() {
        for pair in t.moves.windows(2) {
            stock.sweep(pair[0].to, pair[1].to, &t.tool);
        }
    }
    let (w, h) = (stock.columns, stock.rows);
    let thickness = doc.job.thickness;
    let at = |x: usize, y: usize| stock.heights[y.min(h - 1) * w + x.min(w - 1)];
    let mut picture = image::RgbImage::new(u32::try_from(w).unwrap(), u32::try_from(h).unwrap());
    for y in 0..h {
        for x in 0..w {
            let z = at(x, y);
            // light from the top left, by the slope across two cells
            let dx = at(x + 1, y) - at(x.saturating_sub(1), y);
            let dy = at(x, y + 1) - at(x, y.saturating_sub(1));
            let light = (1.0 + (dy - dx) / (2.0 * stock.cell)).clamp(0.35, 1.6);
            let deep = (-z / thickness).clamp(0.0, 1.0);
            let (r, g, b) = if z.is_nan() || z <= -thickness + 0.01 {
                (40.0, 40.0, 46.0)
            } else {
                (
                    (222.0 - 110.0 * deep) * light,
                    (178.0 - 100.0 * deep) * light,
                    (122.0 - 75.0 * deep) * light,
                )
            };
            let c = |v: f64| v.clamp(0.0, 255.0) as u8;
            picture.put_pixel(
                u32::try_from(x).unwrap(),
                u32::try_from(h - 1 - y).unwrap(),
                image::Rgb([c(r), c(g), c(b)]),
            );
        }
    }
    picture
}

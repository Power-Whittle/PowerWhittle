//! Slab from Photo: the slab's edge found on its photo, shown dashed as a guide until the person
//! has checked it (dragging its points where it is wrong) and said to use it; the slab sized by
//! a line drawn over something measured or by its typed overall size; and its bark trimmed off.

// the geometry reads best in its own letters: u, v on the photo
#![allow(clippy::many_single_char_names)]

use super::diagram::pt;
use super::photo;
use base64::Engine as _;
use eframe::egui;
use powerwhittle_core::cut_list::{CutStock, Measure, Slab, slab};
use powerwhittle_core::document::Units;
use powerwhittle_i18n::tr;

/// What is being dragged on the photo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grab {
    Point(usize),
    Measure,
}

/// The slab view's state while the window is open.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The next drag draws the measure line.
    pub measuring: bool,
    grab: Option<Grab>,
    /// Why the edge could not be found, when it could not.
    pub error: Option<String>,
}

/// Finds the slab's edge on its photo, at its tolerance: a guide, not yet in use.
pub fn find(s: &mut CutStock) -> Result<(), String> {
    let (Some(p), Some(slab)) = (&s.photo, &mut s.slab) else {
        return Ok(());
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(&p.jpeg)
        .map_err(|e| e.to_string())?;
    let rgb = image::load_from_memory(&bytes)
        .map_err(|e| e.to_string())?
        .to_rgb8();
    let (w, h) = (rgb.width() as usize, rgb.height() as usize);
    slab.edge = slab::find_edge(rgb.as_raw(), w, h, slab.tolerance);
    slab.accepted = false;
    s.apply_slab();
    if s.slab.as_ref().is_some_and(|sl| sl.edge.is_empty()) {
        return Err(tr!("clo-slab-not-found"));
    }
    Ok(())
}

/// The slab's settings beside the photo.
pub fn side(ui: &mut egui::Ui, st: &mut State, s: &mut CutStock, units: Units) {
    let Some(before) = s.slab.clone() else {
        return;
    };
    let pixels = s.photo.as_ref().map(|p| p.pixels);
    ui.heading(tr!("clo-slab-heading"));
    ui.weak(tr!("clo-slab-about"));
    if pixels.is_none() {
        ui.label(tr!("clo-slab-load-first"));
        return;
    }
    let mut find_now = false;
    if let Some(slab) = &mut s.slab {
        edge_rows(ui, slab, &mut find_now);
        ui.separator();
        size_rows(ui, st, slab, units);
    }
    if find_now {
        st.error = find(s).err();
    } else if s.slab.as_ref() != Some(&before) {
        s.apply_slab();
    }
    if let Some(e) = &st.error {
        ui.colored_label(ui.visuals().warn_fg_color, e);
    }
    let (Some(slab), Some(px)) = (&s.slab, pixels) else {
        return;
    };
    ui.add_space(4.0);
    match slab.shaped(px) {
        Some(sh) if slab.accepted => {
            ui.strong(tr!(
                "clo-slab-is",
                length = units.length(sh.length, 3),
                width = units.length(sh.width, 3)
            ));
        }
        Some(_) => {
            ui.weak(tr!("clo-slab-not-in-use"));
        }
        None => {
            ui.weak(tr!("clo-slab-needs-size"));
        }
    }
}

/// Finding the edge and saying to use it.
fn edge_rows(ui: &mut egui::Ui, slab: &mut Slab, find_now: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(tr!("clo-slab-tolerance"));
        let r = ui.add(egui::Slider::new(&mut slab.tolerance, 1.0..=100.0).integer());
        if r.drag_stopped() || (r.changed() && !r.dragged()) {
            *find_now = true;
        }
    });
    ui.weak(tr!("clo-slab-tolerance-hint"));
    if ui.button(tr!("clo-slab-find")).clicked() {
        *find_now = true;
    }
    if slab.edge.is_empty() {
        return;
    }
    if slab.accepted {
        ui.weak(tr!("clo-slab-in-use"));
        if ui.button(tr!("clo-slab-check-again")).clicked() {
            slab.accepted = false;
        }
    } else {
        ui.weak(tr!("clo-slab-dashed-hint"));
        if ui.button(tr!("clo-slab-use-edge")).clicked() {
            slab.accepted = true;
        }
    }
}

/// Sizing the slab and trimming its bark.
fn size_rows(ui: &mut egui::Ui, st: &mut State, slab: &mut Slab, units: Units) {
    ui.strong(tr!("clo-slab-size"));
    ui.toggle_value(&mut st.measuring, tr!("clo-slab-draw-measure"))
        .on_hover_text(tr!("clo-slab-measure-hint"));
    if let Some(m) = &mut slab.measure {
        ui.horizontal(|ui| {
            ui.label(tr!("clo-slab-measure-is"));
            crate::form::length_edit(ui, &tr!("clo-slab-measure-is"), &mut m.mm, units, 0.0);
        });
    }
    ui.weak(tr!("clo-slab-measure-hint"));
    ui.label(tr!("clo-slab-overall"));
    ui.horizontal(|ui| {
        let name = tr!("clo-slab-overall");
        crate::form::length_edit(ui, &name, &mut slab.overall[0], units, 0.0);
        ui.label("×");
        crate::form::length_edit(ui, &name, &mut slab.overall[1], units, 0.0);
    });
    ui.weak(tr!("clo-slab-overall-hint"));
    if slab.overall.iter().any(|v| *v > 0.0)
        && let Some(reads) = slab.measure_reads()
    {
        ui.weak(tr!(
            "clo-slab-measure-reads",
            length = units.length(reads, 3)
        ));
    }
    ui.horizontal(|ui| {
        ui.label(tr!("clo-slab-bark"));
        crate::form::length_edit(ui, &tr!("clo-slab-bark"), &mut slab.bark, units, 0.0);
    });
    ui.weak(tr!("clo-slab-bark-hint"));
}

/// The photo as taken, with the edge over it (dashed while it is a guide), its points to drag,
/// the bark trim inside it and the measure line.
pub fn canvas(ui: &mut egui::Ui, st: &mut State, s: &mut CutStock) {
    let Some(p) = &s.photo else {
        ui.label(tr!("clo-slab-load-first"));
        return;
    };
    let Some(texture) = photo::texture(ui.ctx(), &s.id, p) else {
        return;
    };
    let pixels = p.pixels;
    let (w, h) = (f64::from(pixels[0].max(1)), f64::from(pixels[1].max(1)));
    #[allow(clippy::cast_possible_truncation)]
    let ratio = (h / w) as f32;
    let room = ui.available_size() - egui::vec2(16.0, 16.0);
    let side = room.x.min(room.y / ratio).max(1.0);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(side, side * ratio),
        egui::Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect.expand(12.0));
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
    let place = |[u, v]: [f64; 2]| rect.min + egui::vec2(pt(u / w), pt(v / h)) * rect.size();
    let back = |at: egui::Pos2| {
        let share = (at - rect.min) / rect.size();
        [
            f64::from(share.x.clamp(0.0, 1.0)) * w,
            f64::from(share.y.clamp(0.0, 1.0)) * h,
        ]
    };
    let Some(slab) = &mut s.slab else {
        return;
    };
    let before = slab.clone();
    drag(ui, &response, st, slab, &place, &back);
    paint(&painter, slab, pixels, &place);
    let hint = if st.measuring {
        "clo-slab-measure-hint"
    } else {
        "clo-slab-points-hint"
    };
    response.on_hover_text(tr!(hint));
    if *slab != before {
        s.apply_slab();
    }
}

/// Dragging the edge's points, or drawing the measure line; a right click takes a point out.
fn drag(
    ui: &egui::Ui,
    response: &egui::Response,
    st: &mut State,
    slab: &mut Slab,
    place: &impl Fn([f64; 2]) -> egui::Pos2,
    back: &impl Fn(egui::Pos2) -> [f64; 2],
) {
    if response.drag_started()
        && let Some(start) = ui.input(|i| i.pointer.press_origin())
    {
        st.grab = if st.measuring {
            let mm = slab.measure.map_or(0.0, |m| m.mm);
            let at = back(start);
            slab.measure = Some(Measure {
                from: at,
                to: at,
                mm,
            });
            Some(Grab::Measure)
        } else {
            nearest(&slab.edge, start, place).map(Grab::Point)
        };
    }
    if response.dragged()
        && let Some(at) = response.interact_pointer_pos()
    {
        match st.grab {
            Some(Grab::Point(i)) if i < slab.edge.len() => slab.edge[i] = back(at),
            Some(Grab::Measure) => {
                if let Some(m) = &mut slab.measure {
                    m.to = back(at);
                }
            }
            _ => {}
        }
    }
    if response.drag_stopped() {
        if st.grab == Some(Grab::Measure) {
            st.measuring = false;
        }
        st.grab = None;
    }
    if response.secondary_clicked()
        && slab.edge.len() > 3
        && let Some(at) = response.interact_pointer_pos()
        && let Some(i) = nearest(&slab.edge, at, place)
    {
        slab.edge.remove(i);
    }
}

/// The edge point within reach of `at` on the screen, nearest first.
fn nearest(
    edge: &[[f64; 2]],
    at: egui::Pos2,
    place: &impl Fn([f64; 2]) -> egui::Pos2,
) -> Option<usize> {
    (0..edge.len())
        .min_by(|a, b| {
            let d = |i: usize| place(edge[i]).distance(at);
            d(*a).total_cmp(&d(*b))
        })
        .filter(|i| place(edge[*i]).distance(at) <= 12.0)
}

/// The edge, dashed until in use; the bark line inside it; the measure line.
fn paint(
    painter: &egui::Painter,
    slab: &Slab,
    pixels: [u32; 2],
    place: &impl Fn([f64; 2]) -> egui::Pos2,
) {
    let guide = egui::Color32::from_rgb(255, 200, 0);
    if slab.edge.len() >= 3 {
        let mut ring: Vec<_> = slab.edge.iter().map(|p| place(*p)).collect();
        if slab.accepted {
            painter.add(egui::Shape::closed_line(ring.clone(), (2.5, guide)));
        } else {
            ring.push(ring[0]);
            painter.extend(egui::Shape::dashed_line(&ring, (2.0, guide), 8.0, 6.0));
            ring.pop();
        }
        for spot in ring {
            painter.circle(
                spot,
                4.5,
                egui::Color32::from_black_alpha(160),
                (1.5, guide),
            );
        }
        // the bark line: the trimmed outline back on the photo
        if let Some(sh) = slab.shaped(pixels) {
            let inner: Vec<_> = sh
                .outline
                .iter()
                .filter_map(|p| slab.to_photo(*p))
                .map(place)
                .collect();
            if inner.len() >= 3 {
                painter.add(egui::Shape::closed_line(inner, (1.5, photo::EDGE)));
            }
        }
    }
    if let Some(m) = slab.measure {
        let line = egui::Color32::from_rgb(40, 200, 255);
        let (a, b) = (place(m.from), place(m.to));
        painter.line_segment([a, b], (2.5, line));
        painter.circle_filled(a, 4.0, line);
        painter.circle_filled(b, 4.0, line);
    }
}

//! The Photo & Areas window for one stock sheet: a photo of the sheet, pinned by its corners and
//! fitted by moving, growing and turning it, and the areas to work around drawn over it as
//! rectangles and ellipses, each scrap or keep and each turned as it lies.

use super::diagram::pt;
use super::photo;
use eframe::egui;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::cut_list::{Area, AreaKind, AreaShape, CutList, CutStock, SheetPhoto};
use powerwhittle_core::document::Units;
use powerwhittle_i18n::tr;

/// What the window shows: the photo to pin by its corners, or the sheet to draw areas on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Areas,
    Pins,
    /// A slab's edge on its photo.
    Slab,
}

/// What is being dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    /// The selected area, held this far from its centre, mm.
    Move(f64, f64),
    Resize,
    Turn,
    Pin(usize),
}

/// The window's state while it is open.
#[derive(Clone, Debug, Default)]
pub struct Editor {
    /// The stock line shown, by its id.
    pub stock: String,
    pub mode: Mode,
    selected: Option<usize>,
    drag: Option<Drag>,
    /// The slab view's state, for a slab line.
    pub slab: super::slab_editor::State,
}

/// What the person asked of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    LoadPhoto,
}

impl Editor {
    pub fn new(stock: String) -> Self {
        Self {
            stock,
            ..Self::default()
        }
    }
}

/// Draws the window's contents for the stock line the editor names; `margin` is how far every
/// area is kept clear, mm. `None` when that line is gone.
pub fn show(
    ui: &mut egui::Ui,
    ed: &mut Editor,
    list: &mut CutList,
    units: Units,
    margin: f64,
) -> Option<Vec<Ask>> {
    let mut i = list.stock.iter().position(|s| s.id == ed.stock)?;
    let mut asks = Vec::new();
    egui::Panel::left("clo-areas-side")
        .resizable(true)
        .default_size(300.0)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("clo-areas-side-scroll")
                .show(ui, |ui| {
                    side(ui, ed, list, &mut i, units, margin, &mut asks);
                });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        let stock = &mut list.stock[i];
        match (ed.mode, &mut stock.photo) {
            (Mode::Slab, _) if stock.slab.is_some() => {
                super::slab_editor::canvas(ui, &mut ed.slab, stock);
            }
            (Mode::Pins, Some(p)) => pins(ui, ed, &stock.id, p),
            _ => sheet(ui, ed, stock),
        }
    });
    Some(asks)
}

#[allow(clippy::too_many_arguments)]
fn side(
    ui: &mut egui::Ui,
    ed: &mut Editor,
    list: &mut CutList,
    i: &mut usize,
    units: Units,
    margin: f64,
    asks: &mut Vec<Ask>,
) {
    ui.heading(list.stock[*i].title(units));
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(tr!("clo-load-photo"))
            .on_hover_text(tr!("clo-load-photo-hint"))
            .clicked()
        {
            asks.push(Ask::LoadPhoto);
        }
        if list.stock[*i].photo.is_some() && ui.button(tr!("clo-remove-photo")).clicked() {
            list.stock[*i].photo = None;
            ed.mode = Mode::Areas;
        }
    });
    if list.stock[*i].slab.is_some() {
        // a slab's photo is fitted by its edge: the slab or its areas, no pins
        if ed.mode == Mode::Pins {
            ed.mode = Mode::Slab;
        }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut ed.mode, Mode::Slab, tr!("clo-mode-slab"));
            ui.selectable_value(&mut ed.mode, Mode::Areas, tr!("clo-mode-areas"));
        });
        super::slab_editor::side(ui, &mut ed.slab, &mut list.stock[*i], units);
    } else if let Some(p) = &mut list.stock[*i].photo {
        ui.weak(tr!("clo-photo-only-here"));
        ui.horizontal(|ui| {
            ui.selectable_value(&mut ed.mode, Mode::Pins, tr!("clo-mode-pins"))
                .on_hover_text(tr!("clo-mode-pins-hint"));
            ui.selectable_value(&mut ed.mode, Mode::Areas, tr!("clo-mode-areas"));
        });
        fit(ui, p, units);
    }
    ui.separator();
    ui.heading(tr!("clo-areas"));
    ui.horizontal(|ui| {
        for (shape, words) in [
            (AreaShape::Rectangle, "clo-add-rectangle"),
            (AreaShape::Ellipse, "clo-add-ellipse"),
        ] {
            if ui
                .button(tr!(words))
                .on_hover_text(tr!("clo-add-area-hint"))
                .clicked()
            {
                *i = list.own_sheet(*i);
                let s = &mut list.stock[*i];
                ed.stock.clone_from(&s.id);
                s.areas.push(new_area(s, shape));
                ed.selected = Some(s.areas.len() - 1);
                ed.mode = Mode::Areas;
            }
        }
    });
    ui.weak(tr!(
        "clo-areas-kept-clear",
        margin = units.length(margin, 3)
    ));
    let s = &mut list.stock[*i];
    if s.areas.is_empty() {
        ui.label(tr!("clo-no-areas"));
        return;
    }
    for (n, a) in s.areas.iter().enumerate() {
        let text = egui::RichText::new(area_title(n, a)).color(photo::colour(a.kind));
        if ui.selectable_label(ed.selected == Some(n), text).clicked() {
            ed.selected = Some(n);
        }
    }
    let Some(n) = ed.selected.filter(|n| *n < s.areas.len()) else {
        return;
    };
    ui.separator();
    if area_fields(ui, &mut s.areas[n], units) {
        s.areas.remove(n);
        ed.selected = None;
    }
}

/// A new area in the middle of the sheet, a tenth of its size.
fn new_area(s: &CutStock, shape: AreaShape) -> Area {
    let side = (s.length.min(s.width) / 10.0).max(10.0);
    Area {
        shape,
        x: s.length / 2.0,
        y: s.width / 2.0,
        length: side,
        width: side,
        ..Area::default()
    }
}

fn area_title(n: usize, a: &Area) -> String {
    let kind = match a.kind {
        AreaKind::Scrap => tr!("clo-area-scrap"),
        AreaKind::Keep => tr!("clo-area-keep"),
    };
    let shape = match a.shape {
        AreaShape::Rectangle => tr!("clo-area-rectangle"),
        AreaShape::Ellipse => tr!("clo-area-ellipse"),
    };
    let mut out = tr!("clo-area-row", number = n + 1, kind = kind, shape = shape);
    if !a.label.is_empty() {
        out.push_str(": ");
        out.push_str(&a.label);
    }
    out
}

/// The selected area's settings; returns whether it is to be removed.
fn area_fields(ui: &mut egui::Ui, a: &mut Area, units: Units) -> bool {
    let mut remove = false;
    egui::Grid::new("clo-area-grid")
        .num_columns(2)
        .show(ui, |ui| {
            ui.label(tr!("clo-area-kind"));
            ui.horizontal(|ui| {
                ui.radio_value(&mut a.kind, AreaKind::Scrap, tr!("clo-area-scrap"))
                    .on_hover_text(tr!("clo-area-scrap-hint"));
                ui.radio_value(&mut a.kind, AreaKind::Keep, tr!("clo-area-keep"))
                    .on_hover_text(tr!("clo-area-keep-hint"));
            });
            ui.end_row();
            ui.label(tr!("clo-area-shape"));
            ui.horizontal(|ui| {
                ui.radio_value(
                    &mut a.shape,
                    AreaShape::Rectangle,
                    tr!("clo-area-rectangle"),
                );
                ui.radio_value(&mut a.shape, AreaShape::Ellipse, tr!("clo-area-ellipse"));
            });
            ui.end_row();
            ui.label(tr!("clo-area-centre"));
            ui.horizontal(|ui| {
                crate::form::length_edit(ui, &tr!("clo-area-centre-x"), &mut a.x, units, -1e6);
                ui.label(",");
                crate::form::length_edit(ui, &tr!("clo-area-centre-y"), &mut a.y, units, -1e6);
            });
            ui.end_row();
            ui.label(tr!("clo-area-size"));
            ui.horizontal(|ui| {
                crate::form::length_edit(ui, &tr!("clo-area-length"), &mut a.length, units, 0.0);
                ui.label("×");
                crate::form::length_edit(ui, &tr!("clo-area-width"), &mut a.width, units, 0.0);
            });
            ui.end_row();
            ui.label(tr!("clo-area-turn"));
            ui.add(
                Number::new(&mut a.angle)
                    .range(-360.0..=360.0)
                    .suffix("°")
                    .max_decimals(1)
                    .name(tr!("clo-area-turn")),
            );
            ui.end_row();
            ui.label(tr!("clo-area-label"))
                .on_hover_text(tr!("clo-area-label-hint"));
            ui.add(egui::TextEdit::singleline(&mut a.label).desired_width(140.0));
            ui.end_row();
        });
    if ui.button(tr!("clo-remove-area")).clicked() {
        remove = true;
    }
    remove
}

/// Moving, growing and turning the photo, and how solid it is drawn.
fn fit(ui: &mut egui::Ui, p: &mut SheetPhoto, units: Units) {
    egui::CollapsingHeader::new(tr!("clo-photo-fit"))
        .id_salt("clo-photo-fit")
        .default_open(true)
        .show(ui, |ui| {
            egui::Grid::new("clo-photo-fit-grid")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.label(tr!("clo-photo-move-x"));
                    let name = tr!("clo-photo-move-x");
                    crate::form::length_edit(ui, &name, &mut p.shift[0], units, -1e6);
                    ui.end_row();
                    ui.label(tr!("clo-photo-move-y"));
                    let name = tr!("clo-photo-move-y");
                    crate::form::length_edit(ui, &name, &mut p.shift[1], units, -1e6);
                    ui.end_row();
                    ui.label(tr!("clo-photo-grow"));
                    let mut percent = p.scale * 100.0;
                    let r = ui.add(
                        Number::new(&mut percent)
                            .range(10.0..=1000.0)
                            .suffix(" %")
                            .max_decimals(1)
                            .name(tr!("clo-photo-grow")),
                    );
                    if r.changed() {
                        p.scale = percent / 100.0;
                    }
                    ui.end_row();
                    ui.label(tr!("clo-photo-turn"));
                    ui.add(
                        Number::new(&mut p.angle)
                            .range(-360.0..=360.0)
                            .suffix("°")
                            .max_decimals(1)
                            .name(tr!("clo-photo-turn")),
                    );
                    ui.end_row();
                    ui.label(tr!("clo-photo-opacity"));
                    let mut percent = p.opacity * 100.0;
                    let r = ui.add(
                        Number::new(&mut percent)
                            .range(10.0..=100.0)
                            .suffix(" %")
                            .max_decimals(0)
                            .name(tr!("clo-photo-opacity")),
                    );
                    if r.changed() {
                        p.opacity = percent / 100.0;
                    }
                    ui.end_row();
                });
            if ui.button(tr!("clo-photo-reset")).clicked() {
                let fresh = SheetPhoto::default();
                (p.shift, p.scale, p.angle) = (fresh.shift, fresh.scale, fresh.angle);
            }
        });
}

/// Sheet millimetres (Y up) on the screen and back.
#[derive(Clone, Copy)]
struct View {
    origin: egui::Pos2,
    scale: f32,
    height: f32,
}

impl View {
    fn to_screen(self, x: f64, y: f64) -> egui::Pos2 {
        egui::pos2(
            self.origin.x + pt(x) * self.scale,
            self.origin.y + self.height - pt(y) * self.scale,
        )
    }

    fn to_sheet(self, p: egui::Pos2) -> (f64, f64) {
        (
            f64::from((p.x - self.origin.x) / self.scale),
            f64::from((self.origin.y + self.height - p.y) / self.scale),
        )
    }

    /// Screen points as millimetres.
    fn mm(self, points: f32) -> f64 {
        f64::from(points / self.scale)
    }
}

/// The sheet with its photo as fitted and its areas, which are picked, moved, sized and turned
/// with the pointer.
fn sheet(ui: &mut egui::Ui, ed: &mut Editor, s: &mut CutStock) {
    let room = ui.available_size() - egui::vec2(16.0, 16.0);
    let (length, width) = (s.length.max(1.0), s.width.max(1.0));
    let scale = (room.x / pt(length)).min(room.y / pt(width)).max(0.0001);
    let size = egui::vec2(pt(length) * scale, pt(width) * scale);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    let view = View {
        origin: rect.min,
        scale,
        height: size.y,
    };
    let painter = ui.painter_at(rect.expand(12.0));
    painter.rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
    if let Some(p) = &s.photo
        && let Some(t) = photo::texture(ui.ctx(), &s.id, p)
    {
        photo::paint_photo(&painter, &t, p, (length, width), |x, y| {
            view.to_screen(x, y)
        });
    }
    painter.rect_stroke(
        rect,
        0.0,
        (1.0, ui.visuals().text_color()),
        egui::StrokeKind::Outside,
    );
    ed.selected = ed.selected.filter(|n| *n < s.areas.len());
    let shift = ui.input(|i| i.modifiers.shift);
    pointer(&response, ui, ed, s, view, shift);
    photo::paint_areas(&painter, &s.areas, scale, ed.selected, |x, y| {
        view.to_screen(x, y)
    });
    if let Some(a) = ed.selected.map(|n| &s.areas[n]) {
        let c = photo::colour(a.kind);
        for (x, y) in corners(a) {
            painter.rect_filled(
                egui::Rect::from_center_size(view.to_screen(x, y), egui::vec2(8.0, 8.0)),
                1.0,
                c,
            );
        }
        let (tx, ty) = turn_handle(a, view);
        let (cx, cy) = at(a, a.length / 2.0, 0.0);
        let handle = view.to_screen(tx, ty);
        painter.line_segment([view.to_screen(cx, cy), handle], (1.0, c));
        painter.circle_filled(handle, 5.0, c);
    }
    response.on_hover_text(tr!("clo-add-area-hint"));
}

/// The point `(u, v)` of an area's own frame on the sheet.
fn at(a: &Area, u: f64, v: f64) -> (f64, f64) {
    let (sin, cos) = a.angle.to_radians().sin_cos();
    (a.x + u * cos - v * sin, a.y + u * sin + v * cos)
}

/// The corners of the box an area is drawn in, where it is sized from.
fn corners(a: &Area) -> [(f64, f64); 4] {
    let (l, w) = (a.length / 2.0, a.width / 2.0);
    [at(a, -l, -w), at(a, l, -w), at(a, l, w), at(a, -l, w)]
}

/// Where an area's turning handle is: past the middle of its right end.
fn turn_handle(a: &Area, view: View) -> (f64, f64) {
    at(a, a.length / 2.0 + view.mm(22.0), 0.0)
}

/// Picking, moving, sizing and turning areas with the pointer.
fn pointer(
    response: &egui::Response,
    ui: &egui::Ui,
    ed: &mut Editor,
    s: &mut CutStock,
    view: View,
    shift: bool,
) {
    let near = |p: egui::Pos2, (x, y): (f64, f64)| view.to_screen(x, y).distance(p) <= 8.0;
    if response.drag_started()
        && let Some(start) = ui.input(|i| i.pointer.press_origin())
    {
        let (px, py) = view.to_sheet(start);
        let selected = ed.selected.map(|n| &s.areas[n]);
        ed.drag = if selected.is_some_and(|a| near(start, turn_handle(a, view))) {
            Some(Drag::Turn)
        } else if selected.is_some_and(|a| corners(a).iter().any(|c| near(start, *c))) {
            Some(Drag::Resize)
        } else {
            ed.selected = topmost(&s.areas, px, py);
            ed.selected
                .map(|n| Drag::Move(s.areas[n].x - px, s.areas[n].y - py))
        };
    }
    if response.clicked()
        && let Some(p) = response.interact_pointer_pos()
    {
        let (px, py) = view.to_sheet(p);
        ed.selected = topmost(&s.areas, px, py);
    }
    if response.dragged()
        && let (Some(drag), Some(n), Some(p)) =
            (ed.drag, ed.selected, response.interact_pointer_pos())
    {
        let (px, py) = view.to_sheet(p);
        drag_area(&mut s.areas[n], drag, px, py, shift);
    }
    if response.drag_stopped() {
        ed.drag = None;
    }
}

/// The last area drawn (the one on top) holding the point.
fn topmost(areas: &[Area], x: f64, y: f64) -> Option<usize> {
    areas.iter().rposition(|a| a.contains(x, y))
}

#[allow(clippy::many_single_char_names)]
/// Applies a drag to the pointer at `(x, y)` on the sheet; Shift keeps it square (or round)
/// and turns it in steps of 15°.
fn drag_area(a: &mut Area, drag: Drag, x: f64, y: f64, shift: bool) {
    match drag {
        Drag::Move(dx, dy) => (a.x, a.y) = (x + dx, y + dy),
        Drag::Resize => {
            let (u, v) = a.local(x, y);
            let (l, w) = ((u.abs() * 2.0).max(1.0), (v.abs() * 2.0).max(1.0));
            (a.length, a.width) = if shift { (l.max(w), l.max(w)) } else { (l, w) };
        }
        Drag::Turn => {
            let mut angle = (y - a.y).atan2(x - a.x).to_degrees();
            if shift {
                angle = (angle / 15.0).round() * 15.0;
            }
            a.angle = angle;
        }
        Drag::Pin(_) => {}
    }
}

/// The photo as taken, with a pin at each place the sheet's corners are on it, to drag onto
/// them.
fn pins(ui: &mut egui::Ui, ed: &mut Editor, key: &str, p: &mut SheetPhoto) {
    ui.label(tr!("clo-pins-legend"));
    let Some(texture) = photo::texture(ui.ctx(), key, p) else {
        return;
    };
    #[allow(clippy::cast_precision_loss)]
    let ratio = p.pixels[1].max(1) as f32 / p.pixels[0].max(1) as f32;
    let room = ui.available_size() - egui::vec2(16.0, 16.0);
    let w = room.x.min(room.y / ratio).max(1.0);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(w, w * ratio), egui::Sense::click_and_drag());
    let painter = ui.painter_at(rect.expand(16.0));
    let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    painter.image(texture.id(), rect, uv, egui::Color32::WHITE);
    let place = |[u, v]: [f64; 2]| rect.min + egui::vec2(pt(u), pt(v)) * rect.size();
    if response.drag_started()
        && let Some(start) = ui.input(|i| i.pointer.press_origin())
    {
        ed.drag = (0..4)
            .min_by(|a, b| {
                let d = |i: usize| place(p.corners[i]).distance(start);
                d(*a).total_cmp(&d(*b))
            })
            .filter(|i| place(p.corners[*i]).distance(start) <= 16.0)
            .map(Drag::Pin);
    }
    if response.dragged()
        && let (Some(Drag::Pin(i)), Some(at)) = (ed.drag, response.interact_pointer_pos())
    {
        let share = (at - rect.min) / rect.size();
        p.corners[i] = [
            f64::from(share.x.clamp(0.0, 1.0)),
            f64::from(share.y.clamp(0.0, 1.0)),
        ];
    }
    if response.drag_stopped() {
        ed.drag = None;
    }
    let pin = egui::Color32::from_rgb(230, 60, 200);
    let spots: Vec<_> = p.corners.iter().map(|c| place(*c)).collect();
    painter.add(egui::Shape::closed_line(spots.clone(), (1.5, pin)));
    for (n, spot) in spots.into_iter().enumerate() {
        painter.circle(spot, 9.0, egui::Color32::from_black_alpha(160), (2.0, pin));
        painter.text(
            spot,
            egui::Align2::CENTER_CENTER,
            (n + 1).to_string(),
            egui::FontId::proportional(12.0),
            egui::Color32::WHITE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Area {
        Area {
            x: 100.0,
            y: 100.0,
            length: 40.0,
            width: 20.0,
            ..Area::default()
        }
    }

    #[test]
    fn dragging_moves_sizes_and_turns_an_area() {
        let mut a = area();
        drag_area(&mut a, Drag::Move(5.0, -5.0), 200.0, 50.0, false);
        assert_eq!((a.x, a.y), (205.0, 45.0));
        let mut a = area();
        drag_area(&mut a, Drag::Resize, 130.0, 105.0, false);
        assert_eq!((a.length, a.width), (60.0, 10.0));
        drag_area(&mut a, Drag::Resize, 130.0, 105.0, true);
        assert_eq!((a.length, a.width), (60.0, 60.0));
        let mut a = area();
        drag_area(&mut a, Drag::Turn, 100.0, 150.0, false);
        assert!((a.angle - 90.0).abs() < 1e-9);
        drag_area(&mut a, Drag::Turn, 150.0, 120.0, true);
        assert!((a.angle - 15.0).abs() < 1e-9, "{}", a.angle);
    }

    #[test]
    fn the_area_on_top_is_picked() {
        let under = area();
        let over = Area { x: 110.0, ..area() };
        assert_eq!(topmost(&[under, over], 105.0, 100.0), Some(1));
        assert_eq!(topmost(&[area()], 300.0, 300.0), None);
    }
}

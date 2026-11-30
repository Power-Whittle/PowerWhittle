//! The Cut List Optimizer's sheet diagrams: a sheet with its saw pieces, CNC blanks, offcuts,
//! grain and numbered saw cuts, and a blank with its CNC parts. Sizes on them read the way a
//! shop tape does: inches to the nearest 1/16, millimetres to the tenth.

use super::plan::{Blank, Grain, Placement, Rect, Sheet};
use cut_craft_core::document::Units;
use cut_craft_i18n::tr;
use eframe::egui;
use std::collections::BTreeMap;

/// A length as a shop tape reads it, without its unit: `11 3/4` in inches (nearest 1/16),
/// `298.5` in millimetres (to the tenth, no `.0`).
pub fn shop(mm: f64, units: Units) -> String {
    match units {
        Units::Mm => {
            let tenths = (mm * 10.0).round() / 10.0;
            if (tenths - tenths.round()).abs() < 1e-9 {
                format!("{}", tenths.round())
            } else {
                format!("{tenths:.1}")
            }
        }
        Units::Inch => {
            let sixteenths = sixteenths_of(mm);
            let whole = sixteenths / 16;
            let mut num = sixteenths % 16;
            let mut den = 16;
            while num > 0 && num % 2 == 0 {
                num /= 2;
                den /= 2;
            }
            match (whole, num) {
                (_, 0) => whole.to_string(),
                (0, _) => format!("{num}/{den}"),
                _ => format!("{whole} {num}/{den}"),
            }
        }
    }
}

/// A length in whole sixteenths of an inch; a shop length is far inside `i64`.
#[allow(clippy::cast_possible_truncation)]
fn sixteenths_of(mm: f64) -> i64 {
    (mm / 25.4 * 16.0).round() as i64
}

/// Millimetres as screen points: f32 holds any sheet size to far below a point.
#[allow(clippy::cast_possible_truncation)]
fn pt(v: f64) -> f32 {
    v as f32
}

/// `length × width` as [`shop`] reads them.
pub fn shop_size(length: f64, width: f64, units: Units) -> String {
    format!("{} × {}", shop(length, units), shop(width, units))
}

/// The colours the diagrams use, light or dark to suit the theme.
struct Colours {
    sheet: egui::Color32,
    saw: egui::Color32,
    blank: egui::Color32,
    offcut: egui::Color32,
    cut: egui::Color32,
    grain: egui::Color32,
    text: egui::Color32,
    edge: egui::Color32,
}

fn colours(ui: &egui::Ui) -> Colours {
    let dark = ui.visuals().dark_mode;
    Colours {
        sheet: if dark {
            egui::Color32::from_rgb(59, 50, 37)
        } else {
            egui::Color32::from_rgb(222, 210, 190)
        },
        saw: egui::Color32::from_rgb(201, 166, 107),
        blank: egui::Color32::from_rgb(90, 141, 179),
        offcut: if dark {
            egui::Color32::from_rgb(74, 64, 54)
        } else {
            egui::Color32::from_rgb(200, 190, 175)
        },
        cut: egui::Color32::from_rgb(230, 60, 60),
        grain: egui::Color32::from_black_alpha(40),
        text: egui::Color32::from_rgb(27, 27, 27),
        edge: egui::Color32::from_black_alpha(120),
    }
}

/// What a piece is called on the diagrams, by its id: its name and, for several copies, which.
pub type Names = BTreeMap<String, (String, u32)>;

pub fn title(names: &Names, p: &Placement) -> String {
    match names.get(&p.piece) {
        Some((name, qty)) if *qty > 1 => format!("{name} {}", p.copy),
        Some((name, _)) => name.clone(),
        None => p.piece.clone(),
    }
}

/// Maps sheet millimetres (Y up, as the job is) into a screen rectangle `width` wide.
struct Fit {
    origin: egui::Pos2,
    scale: f32,
    height: f32,
}

impl Fit {
    fn new(origin: egui::Pos2, length: f64, width: f64, room: egui::Vec2) -> Self {
        let scale = (room.x / pt(length)).min(room.y / pt(width)).max(0.0001);
        Self {
            origin,
            scale,
            height: pt(width) * scale,
        }
    }

    fn rect(&self, r: &Rect) -> egui::Rect {
        let min = egui::pos2(
            self.origin.x + pt(r.x) * self.scale,
            self.origin.y + self.height - pt(r.y + r.width) * self.scale,
        );
        egui::Rect::from_min_size(
            min,
            egui::vec2(pt(r.length) * self.scale, pt(r.width) * self.scale),
        )
    }

    fn point(&self, x: f64, y: f64) -> egui::Pos2 {
        egui::pos2(
            self.origin.x + pt(x) * self.scale,
            self.origin.y + self.height - pt(y) * self.scale,
        )
    }
}

/// Draws `sheet` filling the width it is given (at most `max_height` tall).
pub fn sheet(ui: &mut egui::Ui, sheet: &Sheet, names: &Names, units: Units, max_height: f32) {
    let c = colours(ui);
    let room = egui::vec2(ui.available_width(), max_height);
    let ratio = pt(sheet.size.width / sheet.size.length.max(1.0));
    let size = egui::vec2(room.x, (room.x * ratio).min(room.y));
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let fit = Fit::new(rect.min, sheet.size.length, sheet.size.width, size);
    let painter = ui.painter_at(rect);
    let whole = Rect {
        x: 0.0,
        y: 0.0,
        length: sheet.size.length,
        width: sheet.size.width,
    };
    let area = fit.rect(&whole);
    painter.rect_filled(area, 0.0, c.sheet);
    for o in &sheet.offcuts {
        painter.rect_filled(fit.rect(o), 0.0, c.offcut);
    }
    for p in &sheet.pieces {
        let r = fit.rect(&p.at);
        painter.rect_filled(r, 0.0, c.saw);
        painter.rect_stroke(r, 0.0, (1.0, c.edge), egui::StrokeKind::Inside);
        label(
            &painter,
            r,
            &title(names, p),
            &shop_size(p.cut.length, p.cut.width, units),
            &c,
        );
    }
    for b in &sheet.blanks {
        let r = fit.rect(&b.at);
        painter.rect_filled(r, 0.0, c.blank);
        painter.rect_stroke(r, 0.0, (1.0, c.edge), egui::StrokeKind::Inside);
        let what = egui_label_blank(b, units);
        label(&painter, r, &what.0, &what.1, &c);
    }
    grain(&painter, area, sheet.grain, &c);
    for cut in &sheet.cuts {
        let (a, b) = (fit.point(cut.x1, cut.y1), fit.point(cut.x2, cut.y2));
        painter.line_segment([a, b], (1.5, c.cut));
        let at = a + egui::vec2(3.0, 3.0);
        painter.text(
            at,
            egui::Align2::LEFT_TOP,
            cut.order.to_string(),
            egui::FontId::proportional(11.0),
            c.cut,
        );
    }
    painter.rect_stroke(area, 0.0, (1.0, c.edge), egui::StrokeKind::Outside);
}

fn egui_label_blank(b: &Blank, units: Units) -> (String, String) {
    (
        tr!("clo-blank-label", label = b.label.clone()),
        shop_size(b.at.length, b.at.width, units),
    )
}

/// Draws a blank and its CNC parts, as it sits on the bed.
pub fn blank(ui: &mut egui::Ui, blank: &Blank, names: &Names, units: Units, max_height: f32) {
    let c = colours(ui);
    let ratio = pt(blank.at.width / blank.at.length.max(1.0));
    let width = ui.available_width().min(max_height / ratio.max(0.01));
    let size = egui::vec2(width, width * ratio);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let fit = Fit::new(rect.min, blank.at.length, blank.at.width, size);
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, c.blank);
    for p in &blank.parts {
        let r = fit.rect(&p.at);
        painter.rect_filled(r, 0.0, c.saw);
        painter.rect_stroke(r, 0.0, (1.0, c.edge), egui::StrokeKind::Inside);
        label(
            &painter,
            r,
            &title(names, p),
            &shop_size(p.cut.length, p.cut.width, units),
            &c,
        );
    }
    painter.rect_stroke(rect, 0.0, (1.0, c.edge), egui::StrokeKind::Inside);
}

/// A piece's name and size in the middle of `r`, when there is room for them.
fn label(painter: &egui::Painter, r: egui::Rect, name: &str, size: &str, c: &Colours) {
    if r.width() < 24.0 || r.height() < 14.0 {
        return;
    }
    let font = egui::FontId::proportional(12.0);
    painter.text(
        r.center() - egui::vec2(0.0, 7.0),
        egui::Align2::CENTER_CENTER,
        name,
        font,
        c.text,
    );
    if r.height() >= 30.0 {
        painter.text(
            r.center() + egui::vec2(0.0, 7.0),
            egui::Align2::CENTER_CENTER,
            size,
            egui::FontId::proportional(10.0),
            c.text,
        );
    }
}

/// Faint wavy lines the way the grain runs.
fn grain(painter: &egui::Painter, area: egui::Rect, grain: Grain, c: &Colours) {
    let step = 6.0;
    match grain {
        Grain::None => {}
        Grain::Length => {
            let mut y = area.top() + step / 2.0;
            while y < area.bottom() {
                painter.line_segment(
                    [egui::pos2(area.left(), y), egui::pos2(area.right(), y)],
                    (0.6, c.grain),
                );
                y += step;
            }
        }
        Grain::Width => {
            let mut x = area.left() + step / 2.0;
            while x < area.right() {
                painter.line_segment(
                    [egui::pos2(x, area.top()), egui::pos2(x, area.bottom())],
                    (0.6, c.grain),
                );
                x += step;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inches_read_to_the_nearest_sixteenth() {
        assert_eq!(shop(11.75 * 25.4, Units::Inch), "11 3/4");
        assert_eq!(shop(0.5 * 25.4, Units::Inch), "1/2");
        assert_eq!(shop(24.0 * 25.4, Units::Inch), "24");
        assert_eq!(shop(5.5625 * 25.4, Units::Inch), "5 9/16");
        // 1/32 over rounds to the nearest sixteenth
        assert_eq!(shop((3.0 + 1.0 / 32.0 - 0.001) * 25.4, Units::Inch), "3");
    }

    #[test]
    fn millimetres_read_to_the_tenth() {
        assert_eq!(shop(762.0, Units::Mm), "762");
        assert_eq!(shop(298.45, Units::Mm), "298.5");
        assert_eq!(shop_size(600.0, 300.0, Units::Mm), "600 × 300");
    }
}

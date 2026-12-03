//! The word processor's buttons, wherever text is edited (Matthew, 2026-12-03: "anywhere there
//! is text to be edited, should use word processor icons"): Bold, Italic, Underline,
//! Strike-through, bullets, indents, alignment across and up and down, each a small drawn
//! icon on one row, no tick boxes or radio buttons.
//!
//! A form whose settings include `bold`, `italic` or `align` shows them as one Style row of
//! these buttons ([`is_format`], [`row`]); Draw Text's rich text box uses the same buttons
//! for the words picked in it.

use super::{Field, Kind, Value, egui};
use powerwhittle_i18n::tr;

/// What a button's icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Bold,
    Italic,
    Underline,
    Strike,
    Bullets,
    IndentLess,
    IndentMore,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Top,
    Middle,
    Bottom,
    LineSpacing,
}

impl Icon {
    /// What pointing at it says, with its key where it has one.
    pub fn hint(self) -> String {
        match self {
            Self::Bold => tr!("format-bold"),
            Self::Italic => tr!("format-italic"),
            Self::Underline => tr!("format-underline"),
            Self::Strike => tr!("format-strike"),
            Self::Bullets => tr!("format-bullets"),
            Self::IndentLess => tr!("format-indent-less"),
            Self::IndentMore => tr!("format-indent-more"),
            Self::AlignLeft => tr!("format-align-left"),
            Self::AlignCenter => tr!("format-align-center"),
            Self::AlignRight => tr!("format-align-right"),
            Self::Top => tr!("format-top"),
            Self::Middle => tr!("format-middle"),
            Self::Bottom => tr!("format-bottom"),
            Self::LineSpacing => tr!("format-line-spacing"),
        }
    }
}

/// One square button showing `icon`, lit while `on`.
pub fn button(ui: &mut egui::Ui, icon: Icon, on: bool) -> egui::Response {
    let edge = ui.spacing().interact_size.y;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::click());
    let visuals = if on {
        ui.visuals().widgets.active
    } else {
        *ui.style().interact(&response)
    };
    let fill = if on {
        ui.visuals().selection.bg_fill
    } else {
        visuals.weak_bg_fill
    };
    ui.painter().rect(
        rect,
        visuals.corner_radius,
        fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let ink = if on {
        ui.visuals().selection.stroke.color
    } else {
        visuals.fg_stroke.color
    };
    draw(ui, icon, rect.shrink(edge * 0.22), ink);
    let response = response.on_hover_text(icon.hint());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, icon.hint()));
    response
}

/// A thin upright line between two sets of buttons.
pub fn gap(ui: &mut egui::Ui) {
    let edge = ui.spacing().interact_size.y;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(4.0, edge), egui::Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.y_range().shrink(edge * 0.15),
        egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
    );
}

/// `icon` drawn in a square `rect` the size of a button, in `ink`, without the button.
pub fn draw_icon(ui: &egui::Ui, icon: Icon, rect: egui::Rect, ink: egui::Color32) {
    draw(ui, icon, rect.shrink(rect.height() * 0.22), ink);
}

/// `icon` drawn in `room` in `ink`.
fn draw(ui: &egui::Ui, icon: Icon, room: egui::Rect, ink: egui::Color32) {
    let painter = ui.painter();
    let thin = egui::Stroke::new(1.3, ink);
    let letter = |text: egui::RichText| {
        let galley = egui::WidgetText::from(text.color(ink).size(room.height() * 1.15))
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            );
        let at = room.center() - galley.size() / 2.0;
        painter.galley(at, galley, ink);
    };
    let lines = |lengths: [f32; 4], align: f32| {
        // four lines down the room, each its share of the width, set left, centre or right
        for (i, share) in lengths.iter().enumerate() {
            #[expect(clippy::cast_precision_loss, reason = "four lines")]
            let y = room.top() + room.height() * (i as f32 + 0.5) / 4.0;
            let w = room.width() * share;
            let x = room.left() + (room.width() - w) * align;
            painter.hline(x..=x + w, y, thin);
        }
    };
    match icon {
        Icon::Bold => bold(ui, room, ink),
        Icon::Italic => letter(egui::RichText::new("I").italics()),
        Icon::Underline => letter(egui::RichText::new("U").underline()),
        Icon::Strike => letter(egui::RichText::new("S").strikethrough()),
        Icon::Bullets => {
            for i in 0..3 {
                #[expect(clippy::cast_precision_loss, reason = "three rows")]
                let y = room.top() + room.height() * (i as f32 + 0.5) / 3.0;
                painter.circle_filled(egui::pos2(room.left() + 1.5, y), 1.6, ink);
                painter.hline(room.left() + 4.5..=room.right(), y, thin);
            }
        }
        Icon::IndentLess | Icon::IndentMore => {
            lines([1.0, 0.55, 0.55, 1.0], 1.0);
            let (y0, y1) = (
                room.top() + room.height() * 0.375,
                room.top() + room.height() * 0.625,
            );
            let x = room.left() + room.width() * 0.3;
            let (tip, back) = if icon == Icon::IndentMore {
                (x, room.left())
            } else {
                (room.left(), x)
            };
            painter.add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(back, y0 - 1.0),
                    egui::pos2(tip, f32::midpoint(y0, y1)),
                    egui::pos2(back, y1 + 1.0),
                ],
                ink,
                egui::Stroke::NONE,
            ));
        }
        Icon::AlignLeft => lines([1.0, 0.6, 0.85, 0.5], 0.0),
        Icon::AlignCenter => lines([1.0, 0.6, 0.85, 0.5], 0.5),
        Icon::AlignRight => lines([1.0, 0.6, 0.85, 0.5], 1.0),
        Icon::LineSpacing => line_spacing(painter, room, thin, ink),
        Icon::Top | Icon::Middle | Icon::Bottom => upright(painter, icon, room, thin, ink),
    }
}

/// Bold's B, drawn twice a hair apart: egui has no bold face of its own.
fn bold(ui: &egui::Ui, room: egui::Rect, ink: egui::Color32) {
    let painter = ui.painter();
    let galley = egui::WidgetText::from(
        egui::RichText::new("B")
            .color(ink)
            .size(room.height() * 1.15),
    )
    .into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let at = room.center() - galley.size() / 2.0;
    painter.galley(at, galley.clone(), ink);
    painter.galley(at + egui::vec2(0.9, 0.0), galley, ink);
}

/// Three lines, and an arrow up and down beside them.
fn line_spacing(painter: &egui::Painter, room: egui::Rect, thin: egui::Stroke, ink: egui::Color32) {
    for i in 0..3 {
        #[expect(clippy::cast_precision_loss, reason = "three lines")]
        let y = room.top() + room.height() * (i as f32 + 0.5) / 3.0;
        painter.hline(room.left() + room.width() * 0.4..=room.right(), y, thin);
    }
    let x = room.left() + room.width() * 0.15;
    painter.vline(x, room.y_range(), thin);
    for (tip, back) in [(room.top(), 2.5), (room.bottom(), -2.5)] {
        painter.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(x - 2.5, tip + back),
                egui::pos2(x, tip),
                egui::pos2(x + 2.5, tip + back),
            ],
            ink,
            egui::Stroke::NONE,
        ));
    }
}

/// A box's top, middle or bottom, and the lines of text against it.
fn upright(
    painter: &egui::Painter,
    icon: Icon,
    room: egui::Rect,
    thin: egui::Stroke,
    ink: egui::Color32,
) {
    let (edge_y, block) = match icon {
        Icon::Top => (room.top(), room.top() + 2.5),
        Icon::Bottom => (room.bottom(), room.bottom() - 2.5 - room.height() * 0.4),
        _ => (f32::NAN, room.center().y - room.height() * 0.2),
    };
    if edge_y.is_finite() {
        painter.hline(room.x_range(), edge_y, thin);
    } else {
        let dash = egui::Stroke::new(1.0, ink.gamma_multiply(0.6));
        painter.hline(room.x_range(), room.center().y, dash);
    }
    for i in 0..2 {
        #[expect(clippy::cast_precision_loss, reason = "two lines")]
        let y = block + room.height() * 0.4 * i as f32;
        let w = room.width() * if i == 0 { 0.8 } else { 0.55 };
        let x = room.center().x - w / 2.0;
        painter.hline(x..=x + w, y, egui::Stroke::new(2.0, ink));
    }
}

/// Whether `f` is one of the text style settings shown on the Style row: a `bold` or
/// `italic` tick box, an `align` choice of left, centre and right, a `line_spacing` number.
pub fn is_format(f: &Field) -> bool {
    match (f.key.as_str(), &f.kind) {
        ("bold" | "italic", Kind::Bool) | ("line_spacing", Kind::Number { .. }) => true,
        ("align", Kind::Choice(options, _)) => options
            .iter()
            .all(|o| matches!(o.value.as_str(), "left" | "center" | "right")),
        _ => false,
    }
}

/// The Style row: a button for each of `fields`' text style settings, on one line.
/// Whether any changed.
pub fn row(ui: &mut egui::Ui, fields: &[&Field], params: &mut Value) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let mut toggled = |ui: &mut egui::Ui, key: &str, icon: Icon| {
            if !fields.iter().any(|f| f.key == key) {
                return;
            }
            let on = params[key].as_bool().unwrap_or_default();
            if button(ui, icon, on).clicked() {
                params[key] = Value::Bool(!on);
                changed = true;
            }
        };
        toggled(ui, "bold", Icon::Bold);
        toggled(ui, "italic", Icon::Italic);
        if fields.iter().any(|f| f.key == "align") {
            gap(ui);
            let now = params["align"].as_str().unwrap_or("left").to_owned();
            for (value, icon) in [
                ("left", Icon::AlignLeft),
                ("center", Icon::AlignCenter),
                ("right", Icon::AlignRight),
            ] {
                if button(ui, icon, now == value).clicked() && now != value {
                    params["align"] = Value::String(value.to_owned());
                    changed = true;
                }
            }
        }
        if let Some(f) = fields.iter().find(|f| f.key == "line_spacing")
            && let Kind::Number { unit, min, max, .. } = &f.kind
        {
            gap(ui);
            let edge = ui.spacing().interact_size.y;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::hover());
            draw(
                ui,
                Icon::LineSpacing,
                rect.shrink(edge * 0.22),
                ui.visuals().text_color(),
            );
            let mut value = params["line_spacing"].as_f64().unwrap_or(100.0);
            let mut drag = powerwhittle_bug_report::number::Number::new(&mut value)
                .name(Icon::LineSpacing.hint())
                .speed(1.0);
            if let (Some(lo), Some(hi)) = (min, max) {
                drag = drag.range(*lo..=*hi);
            }
            if let Some(unit) = unit {
                drag = drag.suffix(format!(" {unit}"));
            }
            if ui
                .add(drag)
                .on_hover_text(Icon::LineSpacing.hint())
                .changed()
            {
                params["line_spacing"] = Value::from(value);
                changed = true;
            }
        }
    });
    changed
}

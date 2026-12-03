//! The font box (Draw Text, Auto Layout Text, Engrave Part Names): each font's name drawn
//! in that font, so a long list can be scrolled by eye, a box to type part of a name, and a
//! list as wide as the box, whatever names scroll past (Matthew, 2026-12-03).
//!
//! A name's picture is made from the font's own letter shapes the first time its row is
//! shown, a few a frame, and kept; rows not yet made show the name in the form's own font.

use super::{Choice, egui};
use powerwhittle_core::font;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// How many names are drawn in their own font each frame; the rest wait a frame or two.
const MADE_A_FRAME: usize = 4;

/// The most rows the open list shows before it scrolls.
const ROWS_SHOWN: f32 = 12.0;

/// A font's name drawn at a pixel height, by font and height: `None` for a font that draws
/// nothing.
type Drawn = HashMap<(String, u32), Option<egui::TextureHandle>>;

/// Names drawn so far.
#[derive(Clone, Default)]
struct Pictures(Arc<Mutex<Drawn>>);

fn pictures(ctx: &egui::Context) -> Pictures {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Pictures>(egui::Id::unique("font_name_pictures"))
            .clone()
    })
}

/// The fonts whose names hold `typed`, ignoring case, in order.
pub fn matching<'a>(options: &'a [Choice], typed: &str) -> Vec<&'a Choice> {
    let typed = typed.trim().to_lowercase();
    options
        .iter()
        .filter(|o| typed.is_empty() || o.label.to_lowercase().contains(&typed))
        .collect()
}

/// The font box: the chosen font's name in that font, opening a list to pick another.
/// The font picked, if one was.
pub fn pick(ui: &mut egui::Ui, options: &[Choice], current: &str) -> Option<String> {
    let row = ui.spacing().interact_size.y;
    // as wide as a drop-down is in this form, never as wide as the longest name
    let width = (ui.available_width()).clamp(4.0 * row, 12.0 * row);
    let id = ui.next_auto_id();
    let typed_id = id.with("typed");
    let shown = options
        .iter()
        .find(|o| o.value == current)
        .map_or(current, |o| o.label.as_str());
    let (rect, button) = ui.allocate_exact_size(egui::vec2(width, row), egui::Sense::click());
    let visuals = ui.style().interact(&button);
    ui.painter().rect(
        rect,
        visuals.corner_radius,
        visuals.weak_bg_fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let inner = rect.shrink2(egui::vec2(ui.spacing().button_padding.x, 2.0));
    let arrow = egui::Rect::from_min_max(
        egui::pos2(inner.right() - 0.6 * row, inner.top()),
        inner.right_bottom(),
    );
    let name_room = egui::Rect::from_min_max(inner.min, egui::pos2(arrow.left(), inner.bottom()));
    let mut budget = MADE_A_FRAME;
    draw_name(
        ui,
        name_room,
        current,
        shown,
        visuals.text_color(),
        &mut budget,
    );
    ui.painter().text(
        arrow.center(),
        egui::Align2::CENTER_CENTER,
        "▾",
        egui::TextStyle::Button.resolve(ui.style()),
        visuals.text_color(),
    );
    let button = button.on_hover_text(shown);
    let mut picked = None;
    let popup = egui::Popup::from_toggle_button_response(&button)
        .width(width)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    popup.show(|ui| {
        ui.set_width(width);
        let mut typed: String = ui.data(|d| d.get_temp(typed_id)).unwrap_or_default();
        let filter = ui.add(
            egui::TextEdit::singleline(&mut typed)
                .hint_text(powerwhittle_i18n::tr!("form-font-find"))
                .desired_width(width),
        );
        if !filter.has_focus() && typed.is_empty() {
            filter.request_focus();
        }
        ui.data_mut(|d| d.insert_temp(typed_id, typed.clone()));
        let found = matching(options, &typed);
        let height = 1.4 * row;
        egui::ScrollArea::vertical()
            .max_height(ROWS_SHOWN * height)
            .auto_shrink([false, true])
            .show_rows(ui, height, found.len(), |ui, rows| {
                for o in &found[rows] {
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), height),
                        egui::Sense::click(),
                    );
                    let chosen = o.value == current;
                    if response.hovered() || chosen {
                        let fill = if chosen {
                            ui.visuals().selection.bg_fill
                        } else {
                            ui.visuals().widgets.hovered.weak_bg_fill
                        };
                        ui.painter().rect_filled(rect, 3.0, fill);
                    }
                    let colour = if chosen {
                        ui.visuals().selection.stroke.color
                    } else {
                        ui.visuals().text_color()
                    };
                    let room = rect.shrink2(egui::vec2(ui.spacing().button_padding.x, 3.0));
                    draw_name(ui, room, &o.value, &o.label, colour, &mut budget);
                    if response.on_hover_text(&o.label).clicked() {
                        picked = Some(o.value.clone());
                    }
                }
            });
        if filter.lost_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
            && let Some(first) = found.first()
        {
            picked = Some(first.value.clone());
        }
    });
    if picked.is_some() {
        egui::Popup::close_all(ui.ctx());
        ui.data_mut(|d| d.remove::<String>(typed_id));
    }
    picked
}

/// `label` in font `font` (its picture, once made) at the left of `room`, in `colour`,
/// cut off at its right; while the picture waits, in the form's own font.
fn draw_name(
    ui: &egui::Ui,
    room: egui::Rect,
    font: &str,
    label: &str,
    colour: egui::Color32,
    budget: &mut usize,
) {
    let pixels = ui.ctx().pixels_per_point();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a row's height in pixels"
    )]
    let tall = (room.height() * pixels).round().max(4.0) as u32;
    let store = pictures(ui.ctx());
    let key = (font.to_owned(), tall);
    let made = store.0.lock().ok().and_then(|m| m.get(&key).cloned());
    let picture = match made {
        Some(picture) => picture,
        None if *budget > 0 => {
            *budget -= 1;
            let picture = render(label, font, tall).map(|image| {
                ui.ctx().load_texture(
                    format!("font name {font} {tall}"),
                    image,
                    egui::TextureOptions::LINEAR,
                )
            });
            if let Ok(mut m) = store.0.lock() {
                m.insert(key, picture.clone());
            }
            picture
        }
        None => {
            ui.ctx().request_repaint();
            None
        }
    };
    let painter = ui.painter_at(room);
    match picture {
        Some(texture) => {
            let size = texture.size_vec2() / pixels;
            let at = egui::Rect::from_min_size(
                egui::pos2(room.left(), room.center().y - size.y / 2.0),
                size,
            );
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(texture.id(), at, uv, colour);
        }
        None => {
            painter.text(
                room.left_center(),
                egui::Align2::LEFT_CENTER,
                label,
                egui::TextStyle::Button.resolve(ui.style()),
                colour,
            );
        }
    }
}

/// `label` drawn in font `font`, white on clear, `tall` pixels high: outlines filled,
/// a single-line font's strokes drawn as lines. `None` when the font draws none of it.
pub fn render(label: &str, font: &str, tall: u32) -> Option<egui::ColorImage> {
    use resvg::tiny_skia;
    let face = font::load(font, false, false, label).ok()?;
    // capitals take two thirds of the row, the rest for descenders and accents
    let cap = f64::from(tall) * 0.62;
    let baseline = f64::from(tall) * 0.8;
    let paths = face.layout(
        label,
        cap,
        font::Align::Left,
        powerwhittle_core::geometry::Point::ZERO,
    );
    if paths.is_empty() {
        return None;
    }
    let right = paths
        .iter()
        .map(|p| p.bounds().max.x)
        .fold(0.0_f64, f64::max);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a name's width in pixels, kept to a few thousand"
    )]
    let wide = (right.ceil() + 2.0).clamp(1.0, 4096.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(wide, tall)?;
    let mut filled = tiny_skia::PathBuilder::new();
    let mut stroked = tiny_skia::PathBuilder::new();
    // y up in the font, down in the picture
    #[expect(clippy::cast_possible_truncation, reason = "pixel positions")]
    let to = |p: powerwhittle_core::geometry::Point| (p.x as f32 + 1.0, (baseline - p.y) as f32);
    for path in &paths {
        let pts = path.flatten(0.1);
        let Some((first, rest)) = pts.split_first() else {
            continue;
        };
        let builder = if path.closed {
            &mut filled
        } else {
            &mut stroked
        };
        let (x, y) = to(*first);
        builder.move_to(x, y);
        for &p in rest {
            let (x, y) = to(p);
            builder.line_to(x, y);
        }
        if path.closed {
            builder.close();
        }
    }
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    if let Some(path) = filled.finish() {
        pixmap.fill_path(
            &path,
            &paint,
            tiny_skia::FillRule::EvenOdd,
            tiny_skia::Transform::identity(),
            None,
        );
    }
    if let Some(path) = stroked.finish() {
        #[expect(clippy::cast_possible_truncation, reason = "a pen a few pixels wide")]
        let width = (f64::from(tall) / 14.0).max(1.0) as f32;
        let stroke = tiny_skia::Stroke {
            width,
            line_cap: tiny_skia::LineCap::Round,
            line_join: tiny_skia::LineJoin::Round,
            ..tiny_skia::Stroke::default()
        };
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            tiny_skia::Transform::identity(),
            None,
        );
    }
    Some(egui::ColorImage::from_rgba_premultiplied(
        [wide as usize, tall as usize],
        pixmap.data(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices(names: &[&str]) -> Vec<Choice> {
        names
            .iter()
            .map(|n| Choice {
                value: (*n).to_owned(),
                label: (*n).to_owned(),
                help: None,
                when: None,
            })
            .collect()
    }

    #[test]
    fn typing_part_of_a_name_keeps_the_fonts_holding_it() {
        let all = choices(&["Noto Sans", "Noto Serif", "Liberation Mono", "DejaVu Sans"]);
        let names = |typed| {
            matching(&all, typed)
                .iter()
                .map(|c| c.label.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(names("noto"), ["Noto Sans", "Noto Serif"]);
        assert_eq!(names(" SANS "), ["Noto Sans", "DejaVu Sans"]);
        assert_eq!(names("").len(), 4);
        assert_eq!(names("comic").len(), 0);
    }

    #[test]
    fn a_name_is_drawn_in_its_own_font() {
        // the test font's letters are boxes: filled, so the picture has ink
        let image = render("HI", "Test Boxes", 24).expect("the test font draws");
        assert_eq!(image.size[1], 24);
        let ink = image.pixels.iter().filter(|p| p.a() > 128).count();
        assert!(ink > 50, "{ink} pixels inked");
        assert!(render("HI", "No Such Font Anywhere", 24).is_none());
    }

    /// A box's width with a long name and a short one: the same, as the list is.
    #[test]
    fn the_box_is_as_wide_with_a_long_name_as_a_short_one() {
        let all = choices(&["A", "A Very Long Font Name That Goes On And On For Ever"]);
        let widths: Vec<f32> = ["A", "A Very Long Font Name That Goes On And On For Ever"]
            .iter()
            .map(|current| {
                let ctx = egui::Context::default();
                let mut width = 0.0;
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        ui.set_max_width(300.0);
                        let before = ui.cursor().min.x;
                        let _ = pick(ui, &all, current);
                        width = ui.min_rect().right() - before;
                    });
                });
                // the font pictures made this frame are not for any screen
                out.textures_delta.clear();
                width
            })
            .collect();
        assert!((widths[0] - widths[1]).abs() < 0.5, "{widths:?}");
    }
}

//! The Final Rendering window's contents: the basic settings on the first line, the rest in
//! More settings, the picture, and the foot line. Only drawing: what is pressed comes back as
//! [`Ask`]s for the window to do.

use super::Settings;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_final_render::look::{Background, Finish, Lighting, SIDES, Size, Stock};
use powerwhittle_final_render::picture::Picture;
use powerwhittle_final_render::source::Source;
use powerwhittle_final_render::warm_up::Quality;
use powerwhittle_i18n::tr;
use std::sync::Arc;

/// The sun dial's diameter, in the theme's row heights.
const DIAL_ROWS: f32 = 3.5;

/// What the window has to show this frame.
pub(super) struct Shown<'a> {
    pub picture: Option<&'a (Arc<Picture>, egui::TextureHandle)>,
    /// A picture warming up, this far (0 to 1).
    pub warming: Option<f32>,
    /// A picture being made to save: its size and how far it is.
    pub saving: Option<(u32, u32, f32)>,
    /// The foot line, red when something is in the way.
    pub foot: Option<(String, bool)>,
    /// The job's own material, named.
    pub job_material: String,
    pub can_save: bool,
}

/// What was pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ask {
    Save,
    Stop,
    TryAgain,
    /// The picture dragged, points: turn the job.
    Turn(egui::Vec2),
    /// Zoom in (over 1) or out.
    Zoom(f32),
}

/// What happened in the window.
pub(super) struct Shows {
    pub asks: Vec<Ask>,
    /// Where the picture goes, points.
    pub area: egui::Rect,
    /// The sun dial or the picture is held: the picture is drawn quickly while it is.
    pub held: bool,
}

/// Draws the window into `ui`, the turntable's section (`turntable`) under More settings.
pub(super) fn show(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    more: &mut bool,
    shown: &Shown<'_>,
    turntable: impl FnOnce(&mut egui::Ui),
) -> Shows {
    let mut asks = vec![];
    let mut held = false;
    egui::Panel::top("final_rendering_settings")
        .frame(crate::app::chrome::nested())
        .show(ui, |ui| {
            basics(ui, settings, shown, &mut asks);
            let header = egui::CollapsingHeader::new(tr!("final-rendering-more"))
                .id_salt("final_rendering_more")
                .open(Some(*more))
                .show(ui, |ui| {
                    held |= details(ui, settings, &shown.job_material);
                });
            let header = header.header_response;
            if header.clicked() {
                *more = !*more;
            }
            header.on_hover_hint(tr!("final-rendering-more.tooltip"));
            turntable(ui);
        });
    egui::Panel::bottom("final_rendering_foot")
        .frame(crate::app::chrome::nested())
        .show(ui, |ui| foot(ui, shown, &mut asks));
    let mut area = egui::Rect::NOTHING;
    egui::CentralPanel::default().show(ui, |ui| {
        let (got, picture_held) = picture(ui, settings.background, shown, &mut asks);
        area = got;
        held |= picture_held;
    });
    Shows { asks, area, held }
}

/// One choice of several on a line: its name, then a button for each, each described.
fn choices<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    name: (&str, &str),
    value: &mut T,
    each: &[(T, &str, &str)],
) {
    ui.label(tr!(name.0)).on_hover_hint(tr!(name.1));
    for &(choice, key, tip) in each {
        ui.selectable_value(value, choice, tr!(key))
            .on_hover_hint(tr!(tip));
    }
}

/// The first line: what is shown, how clean, and Save or Stop.
fn basics(ui: &mut egui::Ui, settings: &mut Settings, shown: &Shown<'_>, asks: &mut Vec<Ask>) {
    ui.horizontal_wrapped(|ui| {
        choices(
            ui,
            ("final-rendering-show", "final-rendering-show.tooltip"),
            &mut settings.source,
            &[
                (
                    Source::AsCarved,
                    "final-rendering-as-carved",
                    "final-rendering-as-carved.tooltip",
                ),
                (
                    Source::AsDesigned,
                    "final-rendering-as-designed",
                    "final-rendering-as-designed.tooltip",
                ),
            ],
        );
        ui.separator();
        choices(
            ui,
            ("final-rendering-quality", "final-rendering-quality.tooltip"),
            &mut settings.quality,
            &[
                (
                    Quality::Draft,
                    "final-rendering-draft",
                    "final-rendering-draft.tooltip",
                ),
                (
                    Quality::Clean,
                    "final-rendering-clean",
                    "final-rendering-clean.tooltip",
                ),
                (
                    Quality::Best,
                    "final-rendering-best",
                    "final-rendering-best.tooltip",
                ),
            ],
        );
        ui.separator();
        let save = ui
            .add_enabled(
                shown.can_save,
                egui::Button::new(tr!("final-rendering-save")),
            )
            .on_hover_hint(tr!("final-rendering-save.tooltip"));
        if save.clicked() {
            asks.push(Ask::Save);
        }
        if (shown.warming.is_some() || shown.saving.is_some())
            && ui
                .button(tr!("final-rendering-stop"))
                .on_hover_hint(tr!("final-rendering-stop.tooltip"))
                .clicked()
        {
            asks.push(Ask::Stop);
        }
    });
}

/// More settings: the material and finish, the light, the background and the size. Whether
/// the sun dial is held.
fn details(ui: &mut egui::Ui, settings: &mut Settings, job_material: &str) -> bool {
    let mut held = false;
    egui::Grid::new("final_rendering_details")
        .num_columns(2)
        .spacing(ui.spacing().item_spacing * egui::vec2(2.0, 1.5))
        .show(ui, |ui| {
            ui.label(tr!("final-rendering-material"))
                .on_hover_hint(tr!("final-rendering-material.tooltip"));
            material(ui, settings, job_material);
            ui.end_row();
            ui.label(tr!("final-rendering-finish"))
                .on_hover_hint(tr!("final-rendering-finish.tooltip"));
            ui.horizontal(|ui| {
                for (finish, key, tip) in [
                    (
                        Finish::Raw,
                        "final-rendering-raw",
                        "final-rendering-raw.tooltip",
                    ),
                    (
                        Finish::Oil,
                        "final-rendering-oil",
                        "final-rendering-oil.tooltip",
                    ),
                    (
                        Finish::Satin,
                        "final-rendering-satin",
                        "final-rendering-satin.tooltip",
                    ),
                ] {
                    ui.selectable_value(&mut settings.finish, finish, tr!(key))
                        .on_hover_hint(tr!(tip));
                }
            });
            ui.end_row();
            ui.label(tr!("final-rendering-lighting"))
                .on_hover_hint(tr!("final-rendering-lighting.tooltip"));
            ui.horizontal(|ui| {
                for (lighting, key, tip) in [
                    (
                        Lighting::Workshop,
                        "final-rendering-workshop",
                        "final-rendering-workshop.tooltip",
                    ),
                    (
                        Lighting::SoftDaylight,
                        "final-rendering-soft-daylight",
                        "final-rendering-soft-daylight.tooltip",
                    ),
                    (
                        Lighting::RakingLight,
                        "final-rendering-raking-light",
                        "final-rendering-raking-light.tooltip",
                    ),
                ] {
                    if ui
                        .selectable_label(settings.lighting == lighting, tr!(key))
                        .on_hover_hint(tr!(tip))
                        .clicked()
                    {
                        // a light setting brings its own direction
                        (settings.lighting, settings.sun) = (lighting, None);
                    }
                }
            });
            ui.end_row();
            ui.label(tr!("final-rendering-sun"))
                .on_hover_hint(tr!("final-rendering-sun.tooltip"));
            ui.horizontal(|ui| {
                held = sun_dial(ui, settings);
                if ui
                    .add_enabled(
                        settings.sun.is_some(),
                        egui::Button::new(tr!("final-rendering-sun-reset")),
                    )
                    .on_hover_hint(tr!("final-rendering-sun-reset.tooltip"))
                    .clicked()
                {
                    settings.sun = None;
                }
            });
            ui.end_row();
            ui.label(tr!("final-rendering-background"))
                .on_hover_hint(tr!("final-rendering-background.tooltip"));
            background(ui, &mut settings.background);
            ui.end_row();
            ui.label(tr!("final-rendering-size"))
                .on_hover_hint(tr!("final-rendering-size.tooltip"));
            size(ui, &mut settings.size);
            ui.end_row();
        });
    held
}

/// Each stock's name in the window.
pub(super) fn stock_name(stock: Stock) -> String {
    tr!(match stock {
        Stock::Pine => "final-rendering-stock-pine",
        Stock::Maple => "final-rendering-stock-maple",
        Stock::BirchPlywood => "final-rendering-stock-birch-plywood",
        Stock::Oak => "final-rendering-stock-oak",
        Stock::Cedar => "final-rendering-stock-cedar",
        Stock::Cherry => "final-rendering-stock-cherry",
        Stock::Mahogany => "final-rendering-stock-mahogany",
        Stock::Walnut => "final-rendering-stock-walnut",
        Stock::Mdf => "final-rendering-stock-mdf",
        Stock::HduFoam => "final-rendering-stock-hdu-foam",
        Stock::PlasticWhite => "final-rendering-stock-plastic-white",
        Stock::AcrylicBlack => "final-rendering-stock-acrylic-black",
        Stock::Aluminium => "final-rendering-stock-aluminium",
        Stock::Brass => "final-rendering-stock-brass",
        Stock::Custom(_) => "final-rendering-job-colour",
    })
}

fn material(ui: &mut egui::Ui, settings: &mut Settings, job_material: &str) {
    let named = settings
        .stock
        .map_or_else(|| job_material.to_owned(), stock_name);
    egui::ComboBox::from_id_salt("final_rendering_material")
        .selected_text(named)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut settings.stock, None, job_material);
            for stock in Stock::ALL {
                ui.selectable_value(&mut settings.stock, Some(stock), stock_name(stock));
            }
        });
}

/// The sun's direction, seen from above: round the dial is round the job (its front edge at
/// the bottom), and nearer the edge is lower in the sky. Whether it is held.
fn sun_dial(ui: &mut egui::Ui, settings: &mut Settings) -> bool {
    let side = ui.spacing().interact_size.y * DIAL_ROWS;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::click_and_drag());
    let response = response.on_hover_hint(tr!("final-rendering-sun.tooltip"));
    let (centre, radius) = (rect.center(), side / 2.0 - 4.0);
    if let Some(at) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        let off = at - centre;
        let azimuth = f64::from((-off.y).atan2(off.x)).to_degrees();
        let elevation = 90.0 * (1.0 - f64::from((off.length() / radius).min(1.0)));
        settings.sun = Some((azimuth, elevation));
    }
    let light = settings.light();
    let visuals = ui.style().interact(&response);
    let painter = ui.painter_at(rect.expand(2.0));
    painter.circle(
        centre,
        radius,
        ui.visuals().extreme_bg_color,
        visuals.fg_stroke,
    );
    // the job's front edge, at the bottom
    painter.text(
        centre + egui::vec2(0.0, radius - 2.0),
        egui::Align2::CENTER_BOTTOM,
        tr!("final-rendering-sun-front"),
        egui::FontId::proportional(ui.text_style_height(&egui::TextStyle::Small)),
        ui.visuals().weak_text_color(),
    );
    #[expect(clippy::cast_possible_truncation, reason = "a point on screen")]
    let dot = {
        let (a, out) = (
            light.azimuth.to_radians(),
            (1.0 - light.elevation / 90.0) * f64::from(radius),
        );
        centre + egui::vec2((a.cos() * out) as f32, (-a.sin() * out) as f32)
    };
    painter.line_segment([centre, dot], visuals.fg_stroke);
    painter.circle_filled(dot, 5.0, egui::Color32::from_rgb(242, 190, 60));
    response.is_pointer_button_down_on()
}

/// A colour picker for one of the background's colours.
fn colour(ui: &mut egui::Ui, rgb: &mut [u8; 3], key: &str) {
    ui.label(tr!(key));
    ui.color_edit_button_srgb(rgb);
}

fn background(ui: &mut egui::Ui, background: &mut Background) {
    ui.horizontal_wrapped(|ui| {
        let default = Background::default();
        let (top, bottom) = match default {
            Background::Gradient(t, b) => (t, b),
            _ => ([92, 96, 104], [28, 30, 34]),
        };
        let kinds = [
            (
                Background::Gradient(top, bottom),
                "final-rendering-gradient",
                "final-rendering-gradient.tooltip",
            ),
            (
                Background::Plain(top),
                "final-rendering-plain",
                "final-rendering-plain.tooltip",
            ),
            (
                Background::Transparent,
                "final-rendering-transparent",
                "final-rendering-transparent.tooltip",
            ),
        ];
        for (kind, key, tip) in kinds {
            let same = std::mem::discriminant(background) == std::mem::discriminant(&kind);
            if ui
                .selectable_label(same, tr!(key))
                .on_hover_hint(tr!(tip))
                .clicked()
                && !same
            {
                *background = kind;
            }
        }
        match background {
            Background::Gradient(top, bottom) => {
                colour(ui, top, "final-rendering-colour-top");
                colour(ui, bottom, "final-rendering-colour-bottom");
            }
            Background::Plain(one) => colour(ui, one, "final-rendering-colour"),
            Background::Transparent => {}
        }
    });
}

fn size(ui: &mut egui::Ui, size: &mut Size) {
    ui.horizontal_wrapped(|ui| {
        for (choice, key, tip) in [
            (
                Size::FullHd,
                "final-rendering-full-hd",
                "final-rendering-full-hd.tooltip",
            ),
            (
                Size::Uhd,
                "final-rendering-uhd",
                "final-rendering-uhd.tooltip",
            ),
            (
                Size::Square,
                "final-rendering-square",
                "final-rendering-square.tooltip",
            ),
        ] {
            ui.selectable_value(size, choice, tr!(key))
                .on_hover_hint(tr!(tip));
        }
        let custom = matches!(size, Size::Custom(..));
        if ui
            .selectable_label(custom, tr!("final-rendering-custom"))
            .on_hover_hint(tr!("final-rendering-custom.tooltip"))
            .clicked()
            && !custom
        {
            let (w, h) = size.pixels();
            *size = Size::Custom(w, h);
        }
        if let Size::Custom(w, h) = size {
            for (side, key) in [(w, "final-rendering-width"), (h, "final-rendering-height")] {
                let name = tr!(key);
                ui.label(&name);
                ui.add(
                    powerwhittle_bug_report::number::Number::new(side)
                        .range(SIDES)
                        .speed(4.0)
                        .suffix(" px")
                        .name(name),
                );
            }
        }
    });
}

/// The picture, as big as fits, over a chequer where it is see-through, the bar over it
/// while one warms up. Where it goes, and whether it is held (dragged).
fn picture(
    ui: &mut egui::Ui,
    background: Background,
    shown: &Shown<'_>,
    asks: &mut Vec<Ask>,
) -> (egui::Rect, bool) {
    let hint_height = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
    let room = ui.available_size() - egui::vec2(0.0, hint_height);
    let (area, response) = ui.allocate_exact_size(room.max(egui::Vec2::ZERO), egui::Sense::drag());
    if response.dragged() {
        asks.push(Ask::Turn(response.drag_delta()));
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            asks.push(Ask::Zoom((scroll / 200.0).exp()));
        }
    }
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, ui.visuals().extreme_bg_color);
    if let Some((made, texture)) = shown.picture {
        #[expect(clippy::cast_precision_loss, reason = "a picture's size")]
        let size = egui::vec2(made.width as f32, made.height as f32);
        let scale = (area.width() / size.x).min(area.height() / size.y);
        let at = egui::Rect::from_center_size(area.center(), size * scale);
        if background == Background::Transparent {
            chequer(&painter, at);
        }
        painter.image(
            texture.id(),
            at,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    }
    let busy = shown
        .saving
        .map(|(w, h, done)| {
            (
                tr!(
                    "final-rendering-saving",
                    width = w,
                    height = h,
                    percent = percent(done)
                ),
                done,
            )
        })
        .or_else(|| {
            shown.warming.map(|done| {
                (
                    tr!("final-rendering-warming", percent = percent(done)),
                    done,
                )
            })
        });
    if let Some((words, done)) = busy {
        let bar = egui::Rect::from_min_size(
            area.left_bottom() - egui::vec2(-8.0, ui.spacing().interact_size.y + 8.0),
            egui::vec2(area.width() - 16.0, ui.spacing().interact_size.y),
        );
        ui.put(bar, egui::ProgressBar::new(done).text(words));
    }
    ui.weak(tr!("final-rendering-drag-hint"));
    (area, response.is_pointer_button_down_on())
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "0 to 100"
)]
fn percent(done: f32) -> u32 {
    (done.clamp(0.0, 1.0) * 100.0).floor() as u32
}

/// A grey chequer, where the picture is see-through.
fn chequer(painter: &egui::Painter, at: egui::Rect) {
    const SQUARE: f32 = 10.0;
    painter.rect_filled(at, 0.0, egui::Color32::from_gray(200));
    let mut y = at.top();
    let mut row = 0;
    while y < at.bottom() {
        let mut x = at.left() + if row % 2 == 0 { 0.0 } else { SQUARE };
        while x < at.right() {
            let square = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(SQUARE, SQUARE));
            painter.rect_filled(square.intersect(at), 0.0, egui::Color32::from_gray(150));
            x += 2.0 * SQUARE;
        }
        y += SQUARE;
        row += 1;
    }
}

/// The foot line: what is in the way in red (with Try again), or a note.
fn foot(ui: &mut egui::Ui, shown: &Shown<'_>, asks: &mut Vec<Ask>) {
    ui.horizontal_wrapped(|ui| match &shown.foot {
        Some((words, true)) => {
            ui.colored_label(ui.visuals().error_fg_color, words);
            if ui
                .button(tr!("final-rendering-try-again"))
                .on_hover_hint(tr!("final-rendering-try-again.tooltip"))
                .clicked()
            {
                asks.push(Ask::TryAgain);
            }
        }
        Some((words, false)) => {
            ui.label(words);
        }
        None => {
            ui.label("");
        }
    });
}

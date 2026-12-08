//! First-time setup drawn as a short welcome, one question a page: a picture over each, a
//! progress bar carved like a groove by a little router bit, big cards to pick from, the
//! material drawn to scale as it is typed, and at the end a job ticket of the answers under
//! a shower of wood chips, with the sample sign one click away. The answers and what they do
//! are [`super::Setup`]'s; this is only how they are asked.

use super::{Maker, Setup, length};
use crate::options::CrashLogs;
use eframe::egui;
use powerwhittle_i18n::tr;

/// The pages, in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::app) enum Step {
    #[default]
    Welcome,
    Machine,
    Units,
    Material,
    Layout,
    CrashReports,
    Ready,
}

impl Step {
    pub const ALL: [Self; 7] = [
        Self::Welcome,
        Self::Machine,
        Self::Units,
        Self::Material,
        Self::Layout,
        Self::CrashReports,
        Self::Ready,
    ];

    fn index(self) -> usize {
        Self::ALL.iter().position(|&s| s == self).unwrap_or(0)
    }

    pub(in crate::app) fn next(self) -> Self {
        Self::ALL[(self.index() + 1).min(Self::ALL.len() - 1)]
    }

    fn back(self) -> Self {
        Self::ALL[self.index().saturating_sub(1)]
    }

    /// The picture over the page, in `crates/help/pictures/welcome/`.
    pub fn art(self) -> &'static str {
        match self {
            Self::Welcome => "welcome/welcome.jpg",
            Self::Machine => "welcome/machine.jpg",
            Self::Units => "welcome/units.jpg",
            Self::Material => "welcome/material.jpg",
            Self::Layout => "welcome/layout.jpg",
            Self::CrashReports => "welcome/crash_reports.jpg",
            Self::Ready => "welcome/ready.jpg",
        }
    }

    fn title(self) -> String {
        match self {
            Self::Welcome => tr!("first-run-welcome-to-cut-craft"),
            Self::Machine => tr!("welcome-machine-title"),
            Self::Units => tr!("welcome-units-title"),
            Self::Material => tr!("welcome-material-title"),
            Self::Layout => tr!("welcome-layout-title"),
            Self::CrashReports => tr!("welcome-crash-title"),
            Self::Ready => tr!("welcome-ready-title"),
        }
    }

    fn lead(self) -> String {
        match self {
            Self::Welcome => tr!("welcome-welcome-lead"),
            Self::Machine => tr!("welcome-machine-lead"),
            Self::Units => tr!("welcome-units-lead"),
            Self::Material => tr!("first-run-new-jobs-start-this-size"),
            Self::Layout => tr!("first-run-layout-note"),
            Self::CrashReports => tr!("first-run-crash-logs-note"),
            Self::Ready => tr!("welcome-ready-lead"),
        }
    }
}

/// What the buttons at the foot asked for.
pub(in crate::app) enum Press {
    /// Start using PowerWhittle: a blank job, or the sample sign opened.
    Done {
        sample: bool,
    },
    Skipped,
}

/// The real program, a picture of each stage, under the welcome: draw, shape, cut.
const TOUR: [(&str, &str); 3] = [
    ("welcome/tour-design.jpg", "welcome-tour-design"),
    ("welcome/tour-model.jpg", "welcome-tour-model"),
    ("welcome/tour-toolpaths.jpg", "welcome-tour-toolpaths"),
];

/// Wood and chip colours: the art's birch and walnut, the icons' blue and magenta.
const BIRCH: egui::Color32 = super::super::chrome::BIRCH;
const WALNUT: egui::Color32 = super::super::chrome::WALNUT;
const CHIPS: [egui::Color32; 5] = [
    BIRCH,
    egui::Color32::from_rgb(0xe8, 0xcf, 0xa8),
    WALNUT,
    egui::Color32::from_rgb(0x3b, 0x6f, 0xc4),
    egui::Color32::from_rgb(0xb0, 0x18, 0x7e),
];

/// The window's width: most of a small screen, no wider than reads well on a big one.
fn width(ctx: &egui::Context) -> f32 {
    let row = ctx.global_style().spacing.interact_size.y;
    (ctx.content_rect().width() * 0.6).clamp(row * 24.0, row * 38.0)
}

/// The whole welcome, one page at a time, in its window. What was pressed, if anything.
pub(in crate::app) fn show(ctx: &egui::Context, setup: &mut Setup) -> Option<Press> {
    let mut press = None;
    let width = width(ctx);
    egui::Modal::new(egui::Id::unique("first_run")).show(ctx, |ui| {
        powerwhittle_bug_report::mark(ui, "First-time setup");
        ui.set_width(width);
        let step = setup.step;
        banner(ui, step.art(), width);
        carved_progress(ui, step);
        super::super::chrome::fade_in(ui, egui::Id::unique("welcome_page_fade"), step);
        ui.add_space(4.0);
        ui.heading(egui::RichText::new(step.title()).size(ui.spacing().interact_size.y * 1.15));
        // two lines' room whether the lead takes one or two, so nothing under it moves
        let lead = ui.add(egui::Label::new(egui::RichText::new(step.lead()).weak()).wrap());
        let two_lines = 2.0 * ui.text_style_height(&egui::TextStyle::Body);
        ui.add_space((two_lines - lead.rect.height()).max(0.0));
        ui.add_space(ui.spacing().item_spacing.y * 2.0);
        // one height for every page, so the dialog stays still as the pages change: room for
        // the tallest question (a long list of machines scrolls)
        let tall = 0.24 * ui.ctx().content_rect().height();
        egui::ScrollArea::vertical()
            .min_scrolled_height(tall)
            .max_height(tall)
            .auto_shrink([false, false])
            .show(ui, |ui| page(ui, setup));
        ui.add_space(4.0);
        ui.separator();
        press = footer(ui, setup);
        if step == Step::Ready {
            confetti(ui);
        }
    });
    press
}

/// The page's own question.
fn page(ui: &mut egui::Ui, setup: &mut Setup) {
    match setup.step {
        Step::Welcome => tour(ui),
        Step::Machine => super::super::CutCraftApp::machine_question(ui, setup),
        Step::Units => units(ui, setup),
        Step::Material => material(ui, setup),
        Step::Layout => {
            // the welcome is narrower than the screen: the cards fit inside it
            let room = ui.available_width();
            super::super::layout_choice::layout_choices(ui, &mut setup.layout, room);
        }
        Step::CrashReports => crash_reports(ui, setup),
        Step::Ready => ticket(ui, setup),
    }
}

/// How tall the page's picture is, as a share of the dialog's width.
const BANNER_STRIP: f32 = 0.34;

/// A page's picture across the top, cut to a wide strip, its corners rounded.
fn banner(ui: &mut egui::Ui, art: &str, width: f32) {
    // the pictures are 16:9; the strip shows the middle of each
    const STRIP: f32 = BANNER_STRIP;
    const PICTURE: f32 = 9.0 / 16.0;
    let cut = (1.0 - STRIP / PICTURE) / 2.0;
    ui.add(
        egui::Image::new(powerwhittle_help::picture_uri(art))
            .fit_to_exact_size(egui::vec2(width, width * STRIP))
            .maintain_aspect_ratio(false)
            .uv(egui::Rect::from_min_max(
                egui::pos2(0.0, cut),
                egui::pos2(1.0, 1.0 - cut),
            ))
            .corner_radius(10.0)
            .alt_text(tr!("welcome-picture-alt")),
    );
}

/// How far along: a pocket carved in birch for each of the five questions, walnut-dark once
/// answered, and "Question 2 of 5" beside them. None is carved on the welcome, all of them
/// on the ticket; the next fills in as the page changes. Nothing here to drag: it only shows.
#[expect(
    clippy::cast_precision_loss,
    reason = "five questions, a handful of points"
)]
fn carved_progress(ui: &mut egui::Ui, step: Step) {
    let questions = Step::ALL.len() - 2;
    let reached = step.index().min(questions) as f32;
    let shown =
        ui.ctx()
            .animate_value_with_time(egui::Id::unique("welcome_progress"), reached, 0.45);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let say = |question: usize| {
            tr!(
                "welcome-question-of",
                question = question,
                questions = questions
            )
        };
        let words = question_of(step).map_or_else(String::new, |(question, _)| say(question));
        // room for the longest the words get, so the bar keeps one length on every page
        let words_width = ui
            .painter()
            .layout_no_wrap(
                say(questions),
                egui::TextStyle::Small.resolve(ui.style()),
                egui::Color32::WHITE,
            )
            .size()
            .x
            + ui.spacing().item_spacing.x * 2.0;
        let height = ui.spacing().interact_size.y * 0.42;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width() - words_width, height),
            egui::Sense::hover(),
        );
        let painter = ui.painter_at(rect);
        let gap = height * 0.6;
        let each = (rect.width() - gap * (questions as f32 - 1.0)) / questions as f32;
        for n in 0..questions {
            let left = rect.left() + n as f32 * (each + gap);
            let pocket =
                egui::Rect::from_min_size(egui::pos2(left, rect.top()), egui::vec2(each, height));
            let radius = height / 2.0;
            painter.rect_filled(pocket, radius, BIRCH.gamma_multiply(0.55));
            // how much of this pocket is carved: whole once answered, filling as it is
            let carved = (shown - n as f32).clamp(0.0, 1.0);
            if carved > 0.001 {
                let cut = egui::Rect::from_min_size(pocket.min, egui::vec2(each * carved, height));
                painter.rect_filled(cut, radius, WALNUT);
            }
        }
        if (shown - reached).abs() > 0.001 {
            ui.ctx().request_repaint();
        }
        let label = egui::Label::new(egui::RichText::new(words).small().color(quiet(ui)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(label);
        });
    });
}

/// Which question `step` is, and of how many: the pages between the welcome and the ticket.
fn question_of(step: Step) -> Option<(usize, usize)> {
    let questions = Step::ALL.len() - 2;
    let at = step.index();
    (1..=questions).contains(&at).then_some((at, questions))
}

/// Under the welcome: the program itself, a picture of each stage, so the first look is of
/// what PowerWhittle does.
fn tour(ui: &mut egui::Ui) {
    let gap = ui.spacing().item_spacing.x * 2.0;
    let card = (ui.available_width() - gap * 2.0) / 3.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (n, (picture, words)) in TOUR.iter().enumerate() {
            ui.vertical(|ui| {
                ui.set_width(card);
                ui.add(
                    egui::Image::new(powerwhittle_help::picture_uri(picture))
                        .fit_to_exact_size(egui::vec2(card, card * 0.62))
                        .corner_radius(6.0)
                        .alt_text(tr!(words)),
                );
                ui.horizontal(|ui| {
                    number_badge(ui, n + 1);
                    ui.add(egui::Label::new(egui::RichText::new(tr!(words)).strong()).wrap());
                });
            });
        }
    });
}

/// A number in a small walnut circle: a stage of the tour.
fn number_badge(ui: &mut egui::Ui, n: usize) {
    let edge = ui.spacing().interact_size.y * 0.9;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), edge / 2.0, WALNUT);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        n.to_string(),
        egui::FontId::proportional(edge * 0.6),
        egui::Color32::WHITE,
    );
}

/// Words a little quieter than the text, but still easy to read on either theme.
fn quiet(ui: &egui::Ui) -> egui::Color32 {
    let visuals = ui.visuals();
    visuals
        .text_color()
        .lerp_to_gamma(visuals.weak_text_color(), 0.45)
}

/// A big card to pick: its mark in white on a round `tint`, its name and a line under,
/// picked or not; the cards of one row are the same height. Whether it was clicked.
fn card(
    ui: &mut egui::Ui,
    width: f32,
    picked: bool,
    tint: egui::Color32,
    mark: &str,
    name: &str,
    about: &str,
) -> bool {
    let fill = if picked {
        ui.visuals().selection.bg_fill.gamma_multiply(0.35)
    } else {
        ui.visuals().faint_bg_color
    };
    let stroke = if picked {
        egui::Stroke::new(2.0, ui.visuals().selection.bg_fill)
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke
    };
    let shown = egui::Frame::group(ui.style())
        .fill(fill)
        .stroke(stroke)
        .corner_radius(10.0)
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(width);
            ui.set_min_height(ui.spacing().interact_size.y * 6.2);
            ui.vertical_centered(|ui| {
                let edge = ui.spacing().interact_size.y * 2.0;
                let (disc, _) =
                    ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::hover());
                ui.painter().circle_filled(disc.center(), edge / 2.0, tint);
                ui.painter().text(
                    disc.center(),
                    egui::Align2::CENTER_CENTER,
                    mark,
                    egui::FontId::proportional(edge * 0.5),
                    egui::Color32::WHITE,
                );
                ui.label(egui::RichText::new(name).strong());
                let about = egui::RichText::new(about).color(quiet(ui));
                ui.add(egui::Label::new(about).wrap());
            });
        })
        .response
        .interact(egui::Sense::click());
    let shown = shown.on_hover_cursor(egui::CursorIcon::PointingHand);
    shown.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, picked, name));
    shown.clicked()
}

/// Cards side by side, each `n`th of the width.
#[expect(clippy::cast_precision_loss, reason = "two or three cards")]
fn card_width(ui: &egui::Ui, n: usize) -> f32 {
    let gap = ui.spacing().item_spacing.x;
    let edges = 2.0 * 12.0 + 4.0;
    (ui.available_width() - gap * (n as f32 - 1.0)) / n as f32 - edges
}

fn units(ui: &mut egui::Ui, setup: &mut Setup) {
    let width = card_width(ui, 2);
    ui.horizontal_top(|ui| {
        if card(
            ui,
            width,
            !setup.inches,
            WALNUT,
            "mm",
            &tr!("first-run-millimetres"),
            &tr!("welcome-units-mm-about"),
        ) {
            setup.set_inches(false);
        }
        if card(
            ui,
            width,
            setup.inches,
            CHIPS[3],
            "in",
            &tr!("first-run-inches"),
            &tr!("welcome-units-inch-about"),
        ) {
            setup.set_inches(true);
        }
    });
    ui.add_space(4.0);
    ui.weak(tr!("first-run-picked-to-match-your-machine"));
}

/// Common sheets, to pick with one click: width, length and thickness, mm.
const SHEETS_MM: [(&str, [f64; 3]); 3] = [
    ("welcome-sheet-full", [2440.0, 1220.0, 18.0]),
    ("welcome-sheet-half", [1220.0, 610.0, 18.0]),
    ("welcome-sheet-small", [600.0, 400.0, 18.0]),
];
const SHEETS_INCH: [(&str, [f64; 3]); 3] = [
    ("welcome-sheet-full", [96.0, 48.0, 0.75]),
    ("welcome-sheet-half", [48.0, 24.0, 0.75]),
    ("welcome-sheet-small", [24.0, 16.0, 0.75]),
];

fn material(ui: &mut egui::Ui, setup: &mut Setup) {
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            egui::Grid::new("first_run_sheet")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    let inches = setup.inches;
                    let [width, length_, thickness] = &mut setup.sheet;
                    ui.label(tr!("first-run-width-x"));
                    length(ui, &tr!("first-run-width-x"), width, inches);
                    ui.end_row();
                    ui.label(tr!("first-run-length-y"));
                    length(ui, &tr!("first-run-length-y"), length_, inches);
                    ui.end_row();
                    ui.label(tr!("first-run-thickness"));
                    length(ui, &tr!("first-run-thickness"), thickness, inches);
                    ui.end_row();
                });
            ui.add_space(6.0);
            ui.weak(tr!("welcome-sheet-common"));
            ui.horizontal_wrapped(|ui| {
                let (sheets, scale) = if setup.inches {
                    (SHEETS_INCH, super::MM_PER_INCH)
                } else {
                    (SHEETS_MM, 1.0)
                };
                for (words, size) in sheets {
                    let mm = size.map(|s| s * scale);
                    let picked = setup
                        .sheet
                        .iter()
                        .zip(mm)
                        .all(|(a, b)| (a - b).abs() < 0.01);
                    if ui.selectable_label(picked, tr!(words)).clicked() {
                        setup.sheet = mm;
                    }
                }
            });
        });
        ui.add_space(12.0);
        board(ui, setup.sheet);
    });
}

/// The material drawn as a board, its width, length and thickness to scale (thin ones still
/// show an edge), so a typo of 10 for 100 is plain to see.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "sizes in millimetres and a few grain lines, drawn in points"
)]
fn board(ui: &mut egui::Ui, sheet: [f64; 3]) {
    let room = ui
        .available_width()
        .min(ui.spacing().interact_size.y * 11.0);
    let tall = room * 0.62;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(room, tall), egui::Sense::hover());
    let [width, length, thickness] = sheet.map(|v| v.max(0.01) as f32);
    // an oblique board: width along, length going back up and right at half size
    let back = egui::vec2(0.5, -0.35);
    let span_x = width + length * back.x;
    let span_y = length * -back.y;
    let thick = (thickness / width.max(length) * 2.0).clamp(0.012, 0.1);
    let scale = (rect.width() * 0.9 / span_x).min(rect.height() * 0.8 / (span_y + span_x * thick));
    let edge = (span_x * thick * scale).max(4.0);
    let origin = egui::pos2(
        rect.center().x - span_x * scale / 2.0,
        rect.center().y + (span_y * scale - edge) / 2.0,
    );
    let front_left = origin;
    let front_right = front_left + egui::vec2(width * scale, 0.0);
    let back_right = front_right + back * length * scale;
    let back_left = front_left + back * length * scale;
    let down = egui::vec2(0.0, edge);
    let painter = ui.painter_at(rect);
    let line = egui::Stroke::new(1.0, WALNUT);
    // front edge, right edge, then the top over them
    painter.add(egui::Shape::convex_polygon(
        vec![
            front_left,
            front_right,
            front_right + down,
            front_left + down,
        ],
        egui::Color32::from_rgb(0xb8, 0x8b, 0x5a),
        line,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            front_right,
            back_right,
            back_right + down,
            front_right + down,
        ],
        egui::Color32::from_rgb(0xa0, 0x76, 0x4a),
        line,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![front_left, front_right, back_right, back_left],
        BIRCH,
        line,
    ));
    // front_left little grain on the top
    for n in 1..5 {
        let share = n as f32 / 5.0;
        let from = front_left + (back_left - front_left) * share;
        let to = front_right + (back_right - front_right) * share;
        painter.line_segment(
            [from + (to - from) * 0.08, to - (to - from) * 0.12],
            egui::Stroke::new(
                1.0,
                egui::Color32::from_rgba_unmultiplied(0x6b, 0x45, 0x2a, 60),
            ),
        );
    }
}

fn crash_reports(ui: &mut egui::Ui, setup: &mut Setup) {
    let width = card_width(ui, 3);
    ui.horizontal_top(|ui| {
        for (choice, tint, mark, name, about) in [
            (
                CrashLogs::Send,
                CHIPS[3],
                "👍",
                tr!("first-run-yes"),
                tr!("welcome-crash-yes-about"),
            ),
            (
                CrashLogs::Ask,
                WALNUT,
                "?",
                tr!("first-run-ask-me-each-time"),
                tr!("welcome-crash-ask-about"),
            ),
            (
                CrashLogs::DontSend,
                CHIPS[4],
                "✋",
                tr!("first-run-no"),
                tr!("welcome-crash-no-about"),
            ),
        ] {
            if card(
                ui,
                width,
                setup.crash_logs == choice,
                tint,
                mark,
                &name,
                &about,
            ) {
                setup.crash_logs = choice;
            }
        }
    });
}

/// The answers as a job ticket: what PowerWhittle will start with.
fn ticket(ui: &mut egui::Ui, setup: &mut Setup) {
    let units = if setup.inches { "in" } else { "mm" };
    let scale = if setup.inches {
        super::MM_PER_INCH
    } else {
        1.0
    };
    let size = format!(
        "{} × {} × {} {units}",
        super::round(setup.sheet[0] / scale),
        super::round(setup.sheet[1] / scale),
        super::round(setup.sheet[2] / scale)
    );
    let no_machine = matches!(setup.maker, Maker::Unpicked) || setup.machine().is_none();
    let machine = match setup.machine() {
        Some(m) if !no_machine => m.name,
        _ => tr!("welcome-ticket-no-machine"),
    };
    let crash = match setup.crash_logs {
        CrashLogs::Send => tr!("first-run-yes"),
        CrashLogs::Ask => tr!("first-run-ask-me-each-time"),
        CrashLogs::DontSend => tr!("first-run-no"),
    };
    let rows = [
        (CHIPS[3], tr!("welcome-ticket-machine"), machine),
        (
            CHIPS[4],
            tr!("welcome-ticket-units"),
            if setup.inches {
                tr!("first-run-inches")
            } else {
                tr!("first-run-millimetres")
            },
        ),
        (BIRCH, tr!("welcome-ticket-material"), size),
        (
            CHIPS[3],
            tr!("welcome-ticket-layout"),
            super::super::layout_choice::name(setup.layout),
        ),
        (CHIPS[4], tr!("welcome-ticket-crash"), crash),
    ];
    egui::Frame::group(ui.style())
        .fill(egui::Color32::from_rgb(0xf6, 0xec, 0xdc))
        .stroke(egui::Stroke::new(
            1.5,
            egui::Color32::from_rgb(0xc9, 0xa9, 0x7a),
        ))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let ink = egui::Color32::from_rgb(0x3a, 0x2a, 0x1c);
            ui.label(
                egui::RichText::new(tr!("welcome-ticket-heading"))
                    .strong()
                    .color(ink),
            );
            ui.add_space(4.0);
            egui::Grid::new("welcome_ticket")
                .num_columns(3)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    for (n, (dot, name, value)) in rows.into_iter().enumerate() {
                        let edge = ui.spacing().interact_size.y * 0.45;
                        let (spot, _) =
                            ui.allocate_exact_size(egui::vec2(edge, edge), egui::Sense::hover());
                        ui.painter().circle_filled(spot.center(), edge / 2.0, dot);

                        ui.label(egui::RichText::new(name).color(ink.gamma_multiply(0.7)));
                        if n == 0 && no_machine {
                            // nothing picked: said plainly, with the way back to pick one
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(value).italics().color(ink));
                                let pick = egui::RichText::new(tr!("welcome-ticket-pick-machine"))
                                    .color(CHIPS[4]);
                                if ui.link(pick).clicked() {
                                    setup.step = Step::Machine;
                                }
                            });
                        } else {
                            ui.label(egui::RichText::new(value).strong().color(ink));
                        }
                        ui.end_row();
                    }
                });
        });
}

/// Wood chips and a few coloured flecks falling over the window when the last page opens,
/// for a couple of seconds; with screen transitions off they are drawn still over the picture.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "seconds and piece numbers turned into points and shades"
)]
fn confetti(ui: &mut egui::Ui) {
    const PIECES: usize = 70;
    const LASTS: f32 = 2.6;
    let id = egui::Id::unique("welcome_confetti");
    let now = ui.input(|i| i.time);
    let since = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || now));
    let moving = super::super::chrome::transitions(ui.ctx());
    let age = if moving { (now - since) as f32 } else { 0.4 };
    if age > LASTS {
        return;
    }
    let area = ui.min_rect();
    let painter = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::unique("welcome_confetti_layer"),
    ));
    let fade = ((LASTS - age) / 0.6).clamp(0.0, 1.0);
    for n in 0..PIECES {
        // the same pieces each time: made from their number
        let pick = |salt: u32| {
            let bits = (n as u32)
                .wrapping_mul(2_654_435_761)
                .wrapping_add(salt.wrapping_mul(40_503));
            ((bits ^ (bits >> 15)).wrapping_mul(2_246_822_519) >> 8) as f32 / (1u32 << 24) as f32
        };
        let x0 = area.left() + area.width() * pick(1);
        let start = area.top() - area.height() * 0.15 * pick(2);
        let fall = area.height() * (0.25 + 0.55 * pick(3));
        let y = start + fall * age + 0.5 * 260.0 * age * age * pick(4);
        let sway = (age * (2.0 + 3.0 * pick(5)) + pick(6) * 6.0).sin() * 14.0;
        let centre = egui::pos2(x0 + sway, y);
        if !area.expand(20.0).contains(centre) {
            continue;
        }
        // held still (motion off), it stays over the picture, clear of the words
        if !moving && centre.y > area.top() + area.width() * BANNER_STRIP {
            continue;
        }
        let colour = CHIPS[n % CHIPS.len()].gamma_multiply(fade);
        let size = egui::vec2(4.0 + 6.0 * pick(7), 2.5 + 3.0 * pick(8));
        let turn = age * (3.0 + 6.0 * pick(9)) + pick(10) * std::f32::consts::TAU;
        let (lift, reach) = turn.sin_cos();
        let corner =
            |dx: f32, dy: f32| centre + egui::vec2(dx * reach - dy * lift, dx * lift + dy * reach);
        let (hx, hy) = (size.x / 2.0, size.y / 2.0);
        painter.add(egui::Shape::convex_polygon(
            vec![
                corner(-hx, -hy),
                corner(hx, -hy),
                corner(hx, hy),
                corner(-hx, hy),
            ],
            colour,
            egui::Stroke::NONE,
        ));
    }
    if moving {
        ui.ctx().request_repaint();
    }
}

/// The foot: Skip Setup on the left; Back and Next (Let's Go on the welcome) on the right,
/// and on the last page the two ways to start. Enter is Next.
fn footer(ui: &mut egui::Ui, setup: &mut Setup) -> Option<Press> {
    let mut press = None;
    let step = setup.step;
    // the welcome is a moment longer to read: its Next waits on nothing
    let can_go_on = step != Step::Machine || setup.ready();
    ui.horizontal(|ui| {
        if step != Step::Ready
            && ui
                .add(
                    egui::Button::new(egui::RichText::new(tr!("welcome-skip")).weak()).frame(false),
                )
                .on_hover_text(tr!("first-run-start-with-cut-craft-s"))
                .clicked()
        {
            press = Some(Press::Skipped);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let primary = |ui: &mut egui::Ui, words: String, enabled: bool| {
                ui.add_enabled(
                    enabled,
                    super::super::chrome::walnut(words)
                        .min_size(egui::vec2(ui.spacing().interact_size.x * 2.6, 0.0)),
                )
            };
            if step == Step::Ready {
                if primary(ui, tr!("welcome-start-sample"), true)
                    .on_hover_text(tr!("welcome-start-sample.tooltip"))
                    .clicked()
                {
                    press = Some(Press::Done { sample: true });
                }
                if ui
                    .button(tr!("welcome-start-blank"))
                    .on_hover_text(tr!("welcome-start-blank.tooltip"))
                    .clicked()
                {
                    press = Some(Press::Done { sample: false });
                }
            } else {
                let words = if step == Step::Welcome {
                    tr!("welcome-lets-go")
                } else {
                    tr!("welcome-next")
                };
                let next = primary(ui, words, can_go_on)
                    .on_disabled_hover_text(tr!("first-run-pick-your-machine-first-or"));
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter)) && can_go_on;
                if next.clicked() || enter {
                    setup.step = step.next();
                }
            }
            if step != Step::Welcome && ui.button(tr!("welcome-back")).clicked() {
                setup.step = step.back();
            }
        });
    });
    press
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_go_in_order_and_stop_at_either_end() {
        assert_eq!(Step::Welcome.back(), Step::Welcome);
        assert_eq!(Step::Ready.next(), Step::Ready);
        let mut at = Step::Welcome;
        for want in &Step::ALL[1..] {
            at = at.next();
            assert_eq!(at, *want);
        }
    }

    #[test]
    fn every_page_picture_is_carried_in_the_help() {
        for step in Step::ALL {
            let art = step.art();
            assert!(
                powerwhittle_help::picture(art).is_some(),
                "{art} is missing from crates/help/pictures"
            );
        }
        for (picture, _) in TOUR {
            assert!(powerwhittle_help::picture(picture).is_some(), "{picture}");
        }
    }

    #[test]
    fn a_common_sheet_is_the_same_size_in_either_units_list() {
        assert_eq!(SHEETS_MM.len(), SHEETS_INCH.len());
        for ((a, _), (b, _)) in SHEETS_MM.iter().zip(SHEETS_INCH) {
            assert_eq!(*a, b, "the same names, in the same order");
        }
    }
}

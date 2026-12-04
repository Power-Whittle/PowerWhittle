//! The Cut List Optimizer window's contents: the toolbar, the pieces and stock tables, the
//! sheet diagrams and the foot with its warnings. It edits a copy of the cut list and the
//! settings and says what the person asked for ([`Ask`]); the app does the asking.

use super::diagram::{self, Names, shop_size};
use super::plan::{Note, Plan, Reason};
use eframe::egui;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::cut_list::{
    CutList, CutOn, CutPiece, CutSettings, CutStock, Goal, PieceGrain, Preference, ShowUnits,
    SizeIs, StockGrain, presets,
};
use powerwhittle_core::document::Units;
use powerwhittle_i18n::tr;

/// What the person asked for, for the app to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    Optimize,
    AddSelected,
    ImportCsv,
    Install,
    Settings,
    ShowOnCanvas(u64),
    SendToJob,
    PrintPlan,
    ExportCsv,
    /// The Photo & Areas window for the stock line at this place.
    Areas(usize),
    /// A photo for the new slab line at this place, then its edge to find.
    SlabFromPhoto(usize),
}

/// The window's own state: what is shown, kept while it is open.
#[derive(Default)]
pub struct View {
    /// The sheet whose diagram is shown.
    pub sheet: usize,
}

/// Everything the window shows and edits.
pub struct Shown<'a> {
    pub list: &'a mut CutList,
    pub settings: &'a mut CutSettings,
    pub plan: Option<&'a Plan>,
    /// The plan was made from another cut list or other settings than these.
    pub out_of_date: bool,
    pub busy: bool,
    pub error: Option<&'a str>,
    pub installed: bool,
    /// The machine's bed, mm, for the foot's line; `None` when it gives none.
    pub bed: Option<(f64, f64)>,
    /// The bit the CNC parts are spaced by, mm.
    pub bit: f64,
    pub units: Units,
}

/// Draws the window's contents; returns what the person asked for.
pub fn show(ui: &mut egui::Ui, view: &mut View, s: Shown<'_>) -> Vec<Ask> {
    let mut asks = Vec::new();
    let Shown {
        list,
        settings,
        plan,
        out_of_date,
        busy,
        error,
        installed,
        bed,
        bit,
        units,
    } = s;
    toolbar(ui, list, settings, installed, busy, &mut asks);
    ui.separator();
    egui::Panel::bottom("clo-foot")
        .resizable(false)
        .show(ui, |ui| {
            foot(
                ui,
                plan,
                list,
                out_of_date,
                error,
                installed,
                bed,
                bit,
                units,
            );
        });
    egui::Panel::left("clo-tables")
        .resizable(true)
        .default_size(ui.available_width() * 0.5)
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("clo-tables-scroll")
                .show(ui, |ui| {
                    pieces(ui, list, units, &mut asks);
                    ui.add_space(12.0);
                    stock(ui, list, units, &mut asks);
                });
        });
    egui::CentralPanel::default().show(ui, |ui| {
        if !installed {
            install_box(ui, &mut asks);
            // a plan made before (kept with the job) still shows below
            if plan.is_none() {
                return;
            }
            ui.add_space(8.0);
        }
        let ready = plan.is_some_and(|p| !p.sheets.is_empty()) && !out_of_date && !busy;
        ui.horizontal(|ui| {
            for (ask, words, hint) in [
                (Ask::SendToJob, "clo-send-to-job", "clo-send-to-job-hint"),
                (Ask::PrintPlan, "clo-print-plan", "clo-print-plan-hint"),
                (Ask::ExportCsv, "clo-export-csv", "clo-export-csv-hint"),
            ] {
                if ui
                    .add_enabled(ready, egui::Button::new(tr!(words)))
                    .on_hover_text(tr!(hint))
                    .on_disabled_hover_text(tr!("clo-send-to-job-not-ready"))
                    .clicked()
                {
                    asks.push(ask);
                }
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("clo-diagrams-scroll")
            .show(ui, |ui| diagrams(ui, view, list, plan, units));
    });
    asks
}

fn toolbar(
    ui: &mut egui::Ui,
    list: &mut CutList,
    settings: &mut CutSettings,
    installed: bool,
    busy: bool,
    asks: &mut Vec<Ask>,
) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(tr!("clo-add-piece"))
            .on_hover_text(tr!("clo-add-piece-hint"))
            .clicked()
        {
            let id = list.new_id("p");
            let n = list.pieces.len() + 1;
            list.pieces.push(CutPiece {
                id,
                name: tr!("clo-new-piece-name", number = n),
                // 24 × 12 in
                length: 609.6,
                width: 304.8,
                ..CutPiece::default()
            });
        }
        if ui
            .button(tr!("clo-add-selected"))
            .on_hover_text(tr!("clo-add-selected-hint"))
            .clicked()
        {
            asks.push(Ask::AddSelected);
        }
        if ui
            .button(tr!("clo-import-csv"))
            .on_hover_text(tr!("clo-import-csv-hint"))
            .clicked()
        {
            asks.push(Ask::ImportCsv);
        }
        ui.separator();
        ui.label(tr!("clo-cut-preference"));
        egui::ComboBox::from_id_salt("clo-preference")
            .selected_text(preference_name(settings.preference))
            .show_ui(ui, |ui| {
                for p in [
                    Preference::Either,
                    Preference::PreferSaw,
                    Preference::CncOnly,
                    Preference::SawOnly,
                ] {
                    ui.selectable_value(&mut settings.preference, p, preference_name(p))
                        .on_hover_text(preference_hint(p));
                }
            });
        ui.label(tr!("clo-optimize-for"));
        goals(ui, settings);
        ui.separator();
        if installed {
            let optimize = ui
                .add_enabled(!busy, egui::Button::new(tr!("clo-optimize")))
                .on_hover_text(tr!("clo-optimize-hint"));
            if optimize.clicked() {
                asks.push(Ask::Optimize);
            }
            if busy {
                ui.spinner();
            }
        } else if ui
            .button(tr!("clo-install"))
            .on_hover_text(tr!("clo-install-hint"))
            .clicked()
        {
            asks.push(Ask::Install);
        }
        if ui
            .button(tr!("clo-settings"))
            .on_hover_text(tr!("clo-settings-hint"))
            .clicked()
        {
            asks.push(Ask::Settings);
        }
        ui.separator();
        ui.label(tr!("clo-units"))
            .on_hover_text(tr!("clo-units-hint"));
        pick(
            ui,
            "clo-units",
            &mut settings.units,
            &[ShowUnits::Inch, ShowUnits::Mm, ShowUnits::Job],
            units_name,
        );
    });
}

/// The Optimize for ticks, in priority order: ticking one adds it last.
/// What to do before the first plan: install the add-on that does the planning, right here.
fn install_box(ui: &mut egui::Ui, asks: &mut Vec<Ask>) {
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.heading(tr!("clo-install-heading"));
            ui.add_space(4.0);
            ui.label(tr!("clo-install-why"));
            ui.add_space(8.0);
            let button = egui::Button::new(egui::RichText::new(tr!("clo-install")).strong())
                .min_size(egui::vec2(0.0, 32.0));
            if ui
                .add(button)
                .on_hover_text(tr!("clo-install-hint"))
                .clicked()
            {
                asks.push(Ask::Install);
            }
            ui.add_space(4.0);
            ui.weak(tr!("clo-install-meanwhile"));
        });
}

fn goals(ui: &mut egui::Ui, settings: &mut CutSettings) {
    for g in [Goal::LeastWaste, Goal::FewestCuts, Goal::FewestSheets] {
        let at = settings.optimize_for.iter().position(|x| *x == g);
        let mut on = at.is_some();
        let text = match at {
            Some(i) if settings.optimize_for.len() > 1 => format!("{} {}", i + 1, goal_name(g)),
            _ => goal_name(g),
        };
        if ui.checkbox(&mut on, text).changed() {
            match at {
                Some(i) => {
                    settings.optimize_for.remove(i);
                }
                None => settings.optimize_for.push(g),
            }
        }
    }
    if settings.optimize_for.is_empty() {
        settings.optimize_for.push(Goal::LeastWaste);
    }
}

fn preference_name(p: Preference) -> String {
    match p {
        Preference::Either => tr!("clo-preference-either"),
        Preference::PreferSaw => tr!("clo-preference-prefer-saw"),
        Preference::CncOnly => tr!("clo-preference-cnc-only"),
        Preference::SawOnly => tr!("clo-preference-saw-only"),
    }
}

fn preference_hint(p: Preference) -> String {
    match p {
        Preference::Either => tr!("clo-preference-either-hint"),
        Preference::PreferSaw => tr!("clo-preference-prefer-saw-hint"),
        Preference::CncOnly => tr!("clo-preference-cnc-only-hint"),
        Preference::SawOnly => tr!("clo-preference-saw-only-hint"),
    }
}

fn goal_name(g: Goal) -> String {
    match g {
        Goal::LeastWaste => tr!("clo-goal-least-waste"),
        Goal::FewestCuts => tr!("clo-goal-fewest-cuts"),
        Goal::FewestSheets => tr!("clo-goal-fewest-sheets"),
    }
}

fn grain_name(g: PieceGrain) -> String {
    match g {
        PieceGrain::Length => tr!("clo-grain-length"),
        PieceGrain::Width => tr!("clo-grain-width"),
        PieceGrain::Either => tr!("clo-grain-either"),
    }
}

fn stock_grain_name(g: StockGrain) -> String {
    match g {
        StockGrain::Length => tr!("clo-stock-grain-length"),
        StockGrain::Width => tr!("clo-stock-grain-width"),
        StockGrain::None => tr!("clo-stock-grain-none"),
    }
}

fn units_name(u: ShowUnits) -> String {
    match u {
        ShowUnits::Inch => tr!("clo-units-inch"),
        ShowUnits::Mm => tr!("clo-units-mm"),
        ShowUnits::Job => tr!("clo-units-job"),
    }
}

fn cut_on_name(c: CutOn) -> String {
    match c {
        CutOn::Saw => tr!("clo-cut-on-saw"),
        CutOn::Cnc => tr!("clo-cut-on-cnc"),
        CutOn::Preference => tr!("clo-cut-on-preference"),
    }
}

/// A combo box of `options`, named by `name`.
fn pick<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    value: &mut T,
    options: &[T],
    name: impl Fn(T) -> String,
) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(name(*value))
        .show_ui(ui, |ui| {
            for &o in options {
                ui.selectable_value(value, o, name(o));
            }
        });
}

fn pieces(ui: &mut egui::Ui, list: &mut CutList, units: Units, asks: &mut Vec<Ask>) {
    ui.heading(tr!("clo-pieces"));
    if list.pieces.is_empty() {
        ui.label(tr!("clo-no-pieces"));
        return;
    }
    ui.weak(tr!("clo-pieces-about"));
    let mut remove = None;
    for (i, p) in list.pieces.iter_mut().enumerate() {
        let id = ui.make_persistent_id(("clo-piece", i));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
            .show_header(ui, |ui| {
                if piece_basics(ui, p, units, asks) {
                    remove = Some(i);
                }
            })
            .body(|ui| piece_details(ui, i, p, units));
    }
    if let Some(i) = remove {
        list.pieces.remove(i);
    }
}

/// A piece's first line: its name, how many and its size. Returns whether to remove it.
fn piece_basics(ui: &mut egui::Ui, p: &mut CutPiece, units: Units, asks: &mut Vec<Ask>) -> bool {
    ui.add(
        egui::TextEdit::singleline(&mut p.name)
            .desired_width(110.0)
            .hint_text(tr!("clo-col-name")),
    );
    if let Some(shape) = p.shape
        && ui
            .small_button("⛓")
            .on_hover_text(tr!("clo-linked-hint"))
            .clicked()
    {
        asks.push(Ask::ShowOnCanvas(shape));
    }
    ui.add(
        Number::new(&mut p.qty)
            .range(1..=999)
            .prefix("× ")
            .name(tr!("clo-col-qty")),
    );
    let linked = p.shape.is_some();
    ui.add_enabled_ui(!linked, |ui| {
        crate::form::length_edit(ui, &tr!("clo-col-length"), &mut p.length, units, 0.0)
    });
    ui.label("×");
    ui.add_enabled_ui(!linked, |ui| {
        crate::form::length_edit(ui, &tr!("clo-col-width"), &mut p.width, units, 0.0)
    });
    if p.shaped {
        ui.label("◆").on_hover_text(tr!("clo-shaped-hint"));
    }
    ui.small_button("×")
        .on_hover_text(tr!("clo-remove-piece"))
        .clicked()
}

/// A row of the details: what it is, its box, and a line on what it does.
fn detail(ui: &mut egui::Ui, key: &str, about: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(tr!(key));
    add(ui);
    ui.end_row();
    ui.label("");
    ui.add(egui::Label::new(egui::RichText::new(tr!(about)).weak().small()).wrap());
    ui.end_row();
}

/// The rest of a piece, opened under its first line, each with what it does.
fn piece_details(ui: &mut egui::Ui, i: usize, p: &mut CutPiece, units: Units) {
    egui::Grid::new(("clo-piece-details", i))
        .num_columns(2)
        .show(ui, |ui| {
            detail(ui, "clo-col-size-is", "clo-size-is-about", |ui| {
                pick(
                    ui,
                    ("clo-size-is", i),
                    &mut p.size_is,
                    &[SizeIs::Finished, SizeIs::Cut],
                    |v| match v {
                        SizeIs::Finished => tr!("clo-size-finished"),
                        SizeIs::Cut => tr!("clo-size-cut"),
                    },
                );
            });
            detail(ui, "clo-col-grain", "clo-grain-about", |ui| {
                pick(
                    ui,
                    ("clo-grain", i),
                    &mut p.grain,
                    &[PieceGrain::Length, PieceGrain::Width, PieceGrain::Either],
                    grain_name,
                );
            });
            detail(ui, "clo-col-banding", "clo-banding-short", |ui| {
                banding(ui, i, p, units);
            });
            detail(ui, "clo-col-cut-on", "clo-cut-on-about", |ui| {
                pick(
                    ui,
                    ("clo-cut-on", i),
                    &mut p.cut_on,
                    &[CutOn::Preference, CutOn::Saw, CutOn::Cnc],
                    cut_on_name,
                );
            });
            detail(ui, "clo-col-material", "clo-piece-material-about", |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut p.material)
                        .desired_width(110.0)
                        .hint_text(tr!("clo-any-material")),
                );
            });
            detail(ui, "clo-col-thickness", "clo-piece-thickness-about", |ui| {
                ui.horizontal(|ui| {
                    let name = tr!("clo-col-thickness");
                    crate::form::length_edit(ui, &name, &mut p.thickness, units, 0.0);
                    if p.thickness <= 0.0 {
                        ui.label(tr!("clo-any-thickness"));
                    }
                });
            });
        });
}

/// The banding button: says which edges are banded, and opens the four edges to set.
fn banding(ui: &mut egui::Ui, i: usize, p: &mut CutPiece, units: Units) {
    let b = &mut p.banding;
    let text = if b.is_none() {
        tr!("clo-banding-none")
    } else {
        let n = b.long.iter().chain(&b.end).filter(|t| **t > 0.0).count();
        tr!("clo-banding-edges", count = n)
    };
    let id = ui.make_persistent_id(("clo-banding", i));
    let button = ui.button(text);
    egui::Popup::menu(&button)
        .id(id)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.label(tr!("clo-banding-about"));
            egui::Grid::new(("clo-banding-grid", i)).show(ui, |ui| {
                for (k, t) in b.long.iter_mut().enumerate() {
                    ui.label(tr!("clo-banding-long", edge = k + 1));
                    crate::form::length_edit(ui, &tr!("clo-col-banding"), t, units, 0.0);
                    ui.end_row();
                }
                for (k, t) in b.end.iter_mut().enumerate() {
                    ui.label(tr!("clo-banding-end", edge = k + 1));
                    crate::form::length_edit(ui, &tr!("clo-col-banding"), t, units, 0.0);
                    ui.end_row();
                }
            });
        });
}

/// Add Stock: a store size, or one of your own.
fn add_stock_menu(ui: &mut egui::Ui, list: &mut CutList, asks: &mut Vec<Ask>) {
    ui.menu_button(tr!("clo-add-stock"), |ui| {
        for preset in presets() {
            if ui.button(preset.name).clicked() {
                let id = list.new_id("s");
                list.stock.push(CutStock {
                    id,
                    length: preset.length,
                    width: preset.width,
                    thickness: 19.05,
                    preset: preset.name.to_owned(),
                    ..CutStock::default()
                });
                ui.close();
            }
        }
        ui.separator();
        if ui.button(tr!("clo-own-size")).clicked() {
            let id = list.new_id("s");
            list.stock.push(CutStock {
                id,
                length: 2438.4,
                width: 1219.2,
                thickness: 19.05,
                ..CutStock::default()
            });
            ui.close();
        }
        if ui
            .button(tr!("clo-slab-from-photo"))
            .on_hover_text(tr!("clo-slab-from-photo-hint"))
            .clicked()
        {
            let id = list.new_id("s");
            // a slab takes any piece until told its thickness and wood
            list.stock.push(CutStock {
                id,
                count: 1,
                slab: Some(powerwhittle_core::cut_list::Slab::default()),
                ..CutStock::default()
            });
            asks.push(Ask::SlabFromPhoto(list.stock.len() - 1));
            ui.close();
        }
    });
}

fn stock(ui: &mut egui::Ui, list: &mut CutList, units: Units, asks: &mut Vec<Ask>) {
    ui.horizontal(|ui| {
        ui.heading(tr!("clo-stock"));
        add_stock_menu(ui, list, asks);
    });
    if list.stock.is_empty() {
        ui.label(tr!("clo-no-stock"));
        return;
    }
    ui.weak(tr!("clo-stock-about"));
    let mut remove = None;
    for (i, s) in list.stock.iter_mut().enumerate() {
        let id = ui.make_persistent_id(("clo-stock", i));
        egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
            .show_header(ui, |ui| {
                if stock_basics(ui, s, units) {
                    remove = Some(i);
                }
            })
            .body(|ui| stock_details(ui, i, s, asks));
    }
    if let Some(i) = remove {
        list.stock.remove(i);
    }
}

/// A stock line's first line: its size, thickness and how many. Returns whether to remove it.
fn stock_basics(ui: &mut egui::Ui, s: &mut CutStock, units: Units) -> bool {
    if !s.preset.is_empty() {
        ui.label(&s.preset);
    }
    let (l, w) = (s.length, s.width);
    crate::form::length_edit(ui, &tr!("clo-col-length"), &mut s.length, units, 0.0);
    ui.label("×");
    crate::form::length_edit(ui, &tr!("clo-col-width"), &mut s.width, units, 0.0);
    if (s.length, s.width) != (l, w) {
        s.preset.clear();
    }
    ui.label("×");
    crate::form::length_edit(ui, &tr!("clo-col-thickness"), &mut s.thickness, units, 0.0)
        .on_hover_text(tr!("clo-thickness-any-hint"));
    if s.thickness <= 0.0 {
        ui.label(tr!("clo-any-thickness"));
    }
    // 0 is as many as needed, said beside the box
    ui.add(
        Number::new(&mut s.count)
            .range(0..=999)
            .prefix("× ")
            .name(tr!("clo-col-how-many")),
    );
    if s.count == 0 {
        ui.label(tr!("clo-as-many-as-needed"));
    }
    ui.small_button("×")
        .on_hover_text(tr!("clo-remove-stock"))
        .clicked()
}

/// The rest of a stock line, opened under its first line, each with what it does.
fn stock_details(ui: &mut egui::Ui, i: usize, s: &mut CutStock, asks: &mut Vec<Ask>) {
    egui::Grid::new(("clo-stock-details", i))
        .num_columns(2)
        .show(ui, |ui| {
            detail(ui, "clo-col-material", "clo-stock-material-about", |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut s.material)
                        .desired_width(110.0)
                        .hint_text(tr!("clo-any-material")),
                );
            });
            detail(
                ui,
                "clo-col-grain-direction",
                "clo-stock-grain-about",
                |ui| {
                    pick(
                        ui,
                        ("clo-stock-grain", i),
                        &mut s.grain,
                        &[StockGrain::Length, StockGrain::Width, StockGrain::None],
                        stock_grain_name,
                    );
                },
            );
            detail(ui, "clo-col-photo", "clo-photo-areas-hint", |ui| {
                let words = match s.areas.len() {
                    0 if s.photo.is_none() => tr!("clo-photo-areas"),
                    n => tr!("clo-photo-areas-count", count = n),
                };
                if ui.button(words).clicked() {
                    asks.push(Ask::Areas(i));
                }
            });
        });
}

/// What each piece is called on the diagrams and in the job.
pub fn piece_names(list: &CutList) -> Names {
    list.pieces
        .iter()
        .map(|p| (p.id.clone(), (p.name.clone(), p.qty)))
        .collect()
}

fn diagrams(ui: &mut egui::Ui, view: &mut View, list: &CutList, plan: Option<&Plan>, units: Units) {
    let Some(plan) = plan.filter(|p| !p.sheets.is_empty()) else {
        ui.label(tr!("clo-no-plan"));
        return;
    };
    let names = piece_names(list);
    view.sheet = view.sheet.min(plan.sheets.len() - 1);
    ui.horizontal_wrapped(|ui| {
        for (i, s) in plan.sheets.iter().enumerate() {
            let stock = list.stock.iter().find(|st| st.id == s.stock);
            let what = stock.map_or_else(String::new, |st| stock_title(st, units));
            let text = tr!("clo-sheet-tab", number = i + 1, stock = what);
            ui.selectable_value(&mut view.sheet, i, text);
        }
    });
    let sheet = &plan.sheets[view.sheet];
    let saw = sheet.pieces.len();
    let cnc: usize = sheet.blanks.iter().map(|b| b.parts.len()).sum();
    ui.label(tr!(
        "clo-sheet-summary",
        saw = saw,
        cnc = cnc,
        cuts = sheet.cuts.len(),
        waste = format!("{:.0}", sheet.waste * 100.0)
    ));
    let stock = list.stock.iter().find(|st| st.id == sheet.stock);
    diagram::sheet(ui, sheet, stock, &names, units, 420.0);
    for b in &sheet.blanks {
        ui.add_space(8.0);
        ui.strong(tr!(
            "clo-blank-title",
            label = b.label.clone(),
            size = shop_size(b.at.length, b.at.width, units)
        ));
        diagram::blank(ui, b, &names, units, 260.0);
    }
}

pub fn stock_title(s: &CutStock, units: Units) -> String {
    s.title(units)
}

/// The foot: a red line for each thing that needs the person, then the shop's numbers.
#[allow(clippy::too_many_arguments)]
fn foot(
    ui: &mut egui::Ui,
    plan: Option<&Plan>,
    list: &CutList,
    out_of_date: bool,
    error: Option<&str>,
    installed: bool,
    bed: Option<(f64, f64)>,
    bit: f64,
    units: Units,
) {
    let red = ui.visuals().error_fg_color;
    let warn = |ui: &mut egui::Ui, text: String| {
        ui.colored_label(red, format!("⚠ {text}"));
    };
    if !installed {
        warn(ui, tr!("clo-warn-not-installed"));
    }
    if let Some(e) = error {
        warn(ui, e.to_owned());
    }
    if out_of_date && plan.is_some() {
        warn(ui, tr!("clo-warn-out-of-date"));
    }
    if let Some(plan) = plan {
        for line in warnings(plan, list, bed, units) {
            warn(ui, line);
        }
    }
    ui.horizontal_wrapped(|ui| {
        let bed = bed.map_or_else(
            || tr!("clo-no-bed"),
            |(l, w)| tr!("clo-bed", size = shop_size(l, w, units)),
        );
        ui.weak(tr!(
            "clo-foot-numbers",
            bit = units.length(bit, 2),
            bed = bed
        ));
        if let Some(plan) = plan {
            ui.weak(tr!(
                "clo-plan-numbers",
                sheets = plan.sheets.len(),
                cuts = plan.total_cuts,
                placed = plan.placed()
            ));
        }
    });
}

/// The plan's warnings in words: pieces left out and why, and its notes.
pub fn warnings(plan: &Plan, list: &CutList, bed: Option<(f64, f64)>, units: Units) -> Vec<String> {
    let name = |id: &str| {
        list.pieces
            .iter()
            .find(|p| p.id == id)
            .map_or_else(|| id.to_owned(), |p| p.name.clone())
    };
    let size = |id: &str| {
        list.pieces
            .iter()
            .find(|p| p.id == id)
            .map_or_else(String::new, |p| shop_size(p.length, p.width, units))
    };
    let bed = bed.map_or_else(String::new, |(l, w)| shop_size(l, w, units));
    let mut out = Vec::new();
    let mut said = std::collections::BTreeSet::new();
    for u in &plan.unplaced {
        if !said.insert((u.piece.clone(), u.reason as u8)) {
            continue;
        }
        let copies = plan
            .unplaced
            .iter()
            .filter(|v| v.piece == u.piece && v.reason == u.reason)
            .count();
        let (piece, size) = (name(&u.piece), size(&u.piece));
        out.push(match u.reason {
            Reason::TooBigForBed => tr!(
                "clo-warn-too-big-for-bed",
                piece = piece,
                size = size,
                bed = bed.clone()
            ),
            Reason::TooBigForStock => tr!("clo-warn-too-big-for-stock", piece = piece, size = size),
            Reason::OutOfStock => tr!("clo-warn-out-of-stock", piece = piece, copies = copies),
            Reason::NoStock => tr!("clo-warn-no-stock", piece = piece),
            Reason::NoSize => tr!("clo-warn-no-size", piece = piece),
            Reason::Other => tr!("clo-warn-other", piece = piece),
        });
    }
    for n in &plan.notes {
        match n {
            Note::ShapedOnSaw { piece } => {
                out.push(tr!("clo-warn-shaped-on-saw", piece = name(piece)));
            }
            Note::NoBed => out.push(tr!("clo-warn-no-bed")),
            Note::Other => {}
        }
    }
    out
}

/// Under a setting: what it does in a line, and where it is used under More.
fn about(ui: &mut egui::Ui, key: &str, hint: &str) {
    ui.label("");
    ui.vertical(|ui| {
        ui.set_max_width(360.0);
        ui.add(egui::Label::new(egui::RichText::new(tr!(hint)).weak().small()).wrap());
        egui::CollapsingHeader::new(egui::RichText::new(tr!("clo-more")).small())
            .id_salt((key, "more"))
            .show(ui, |ui| {
                ui.add(egui::Label::new(tr!(&format!("{key}-more"))).wrap());
            });
    });
    ui.end_row();
}

/// The add-on's settings, for its Settings window: lengths in `units`. Returns whether any
/// changed.
pub fn settings_form(ui: &mut egui::Ui, s: &mut CutSettings, units: Units, bit: f64) -> bool {
    let before = s.clone();
    egui::Grid::new("clo-settings-grid")
        .num_columns(2)
        .striped(true)
        .show(ui, |ui| {
            let row = |ui: &mut egui::Ui, key: &str, hint: &str, mm: &mut f64| {
                ui.label(tr!(key)).on_hover_text(tr!(hint));
                crate::form::length_edit(ui, &tr!(key), mm, units, 0.0);
                ui.end_row();
                about(ui, key, hint);
            };
            row(ui, "clo-set-kerf", "clo-set-kerf-hint", &mut s.saw_kerf);
            row(
                ui,
                "clo-set-edge-trim",
                "clo-set-edge-trim-hint",
                &mut s.edge_trim,
            );
            row(
                ui,
                "clo-set-clamp-margin",
                "clo-set-clamp-margin-hint",
                &mut s.clamp_margin,
            );
            row(
                ui,
                "clo-set-extra-trim",
                "clo-set-extra-trim-hint",
                &mut s.extra_for_trimming,
            );
            row(
                ui,
                "clo-set-min-offcut",
                "clo-set-min-offcut-hint",
                &mut s.min_offcut,
            );
            row(
                ui,
                "clo-set-area-margin",
                "clo-set-area-margin-hint",
                &mut s.area_margin,
            );
            ui.label(tr!("clo-set-bit"))
                .on_hover_text(tr!("clo-set-bit-hint"));
            ui.horizontal(|ui| {
                let mut own = s.bit_diameter.is_some();
                if ui.checkbox(&mut own, tr!("clo-set-bit-own")).changed() {
                    s.bit_diameter = own.then_some(bit);
                }
                match &mut s.bit_diameter {
                    Some(mm) => {
                        crate::form::length_edit(ui, &tr!("clo-set-bit"), mm, units, 0.0);
                    }
                    None => {
                        ui.weak(tr!("clo-set-bit-from-profile", size = units.length(bit, 2)));
                    }
                }
            });
            ui.end_row();
            about(ui, "clo-set-bit", "clo-set-bit-hint");
            ui.label(tr!("clo-set-add-pieces"))
                .on_hover_text(tr!("clo-set-add-pieces-hint"));
            ui.horizontal(|ui| {
                use powerwhittle_core::cut_list::AddPieces;
                ui.radio_value(
                    &mut s.add_pieces,
                    AddPieces::WhenSent,
                    tr!("clo-set-when-sent"),
                );
                ui.radio_value(
                    &mut s.add_pieces,
                    AddPieces::StraightAway,
                    tr!("clo-set-straight-away"),
                );
            });
            ui.end_row();
            about(ui, "clo-set-add-pieces", "clo-set-add-pieces-hint");
        });
    *s != before
}

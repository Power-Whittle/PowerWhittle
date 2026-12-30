//! The Canvas window layout: the whole window is the drawing. A thin header holds the
//! tabs and a Find a Tool box; the tools, the open tool's form and the job's lists float
//! over the view (`docs/superpowers/specs/2026-11-24-shared-tool-model-design.md`).

use super::bars::{Bar, Room};
use super::custom_toolbars::{FAVOURITES_TAB, PALETTE, TOOLPATHS_BAR};
use super::installed::GADGETS;
use super::{CutCraftApp, INSPECTOR_TABS, RIBBON_TABS, TOOL_ICON_ROWS, egui, gui};
use crate::bars::Place;
use crate::options::{CanvasFlyouts, CanvasFormBeside, WindowLayout};
use crate::tool_names::{group_name, page_tab_name};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::tr;

/// How much of the view's height a floating form opens at, the frame before it is
/// measured to fit what it shows.
const FORM_SHARE: f32 = 0.8;

/// The fewest rows a floating form is, however little its tab holds.
const FORM_FEWEST_ROWS: f32 = 6.0;

/// How wide the Find a Tool box is, in rows: room for a few words.
const SEARCH_ROWS: f32 = 10.0;

/// How wide the Find a Tool box is drawn, its frame and all.
pub(super) fn search_width(ui: &egui::Ui) -> f32 {
    let s = ui.spacing();
    SEARCH_ROWS * s.interact_size.y + 2.0 * s.button_padding.x
}

/// How much of the view's height an open list (Sheets, Layers, Toolpaths…) may take.
const LIST_SHARE: f32 = 0.6;

/// What the Canvas layout has open: the palette's group (by name, so it stays the same
/// group when another machine offers other groups) whose tools fly out beside it, and the
/// chip (an index into `INSPECTOR_TABS`) whose list floats above the chips.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct CanvasState {
    pub group: Option<&'static str>,
    /// Where the open group's icon was drawn: its list opens level with it, so the pointer
    /// goes straight across to it (#1035)
    pub group_icon: Option<egui::Rect>,
    /// The open group's list was clicked open, so (on hover too) it stays till its icon is
    /// clicked again, a tool is picked, Esc, or a click elsewhere (#1146)
    pub kept: bool,
    /// Where the pointer was last over the open group's icon: heading from there toward
    /// the list, it may cross other groups without opening them
    pub aim_from: Option<egui::Pos2>,
    /// Another group pointed at on the way to the list, and since when: resting on it
    /// that long opens it after all
    pub passing: Option<(&'static str, f64)>,
    /// The group whose list was closed by a click or Esc with the pointer on its icon:
    /// pointing does not open it again till the pointer has left the icon
    pub shut: Option<&'static str>,
    pub chip: Option<usize>,
    /// The bar or list the open form's tool was picked from (Matthew, 2026-12-03: "if the
    /// tool launches from menu x, stay on menu x"), for the form to float beside it; none
    /// when it was opened another way (its shortcut, Find a Tool)
    pub form_from: Option<egui::Id>,
    /// The form `form_from` is for: another form opened another way has none
    pub form_for: Option<&'static str>,
}

impl CanvasState {
    /// Closes the open group's list (Esc), if one is open; whether one was.
    pub fn close_list(&mut self) -> bool {
        let Some(open) = self.group.take() else {
            return false;
        };
        self.shut = Some(open);
        true
    }
}

/// The id of the list a Canvas header tab opens beside the modeling bar: Favorites,
/// Gadgets or a toolbar of your own.
fn header_list_id() -> egui::Id {
    egui::Id::unique("canvas_header_list")
}

/// Notes where a bar or list a tool can be picked from was drawn, and whether it runs
/// across, for a form opened from it to float beside it.
pub(super) fn note_list(ctx: &egui::Context, id: egui::Id, rect: egui::Rect, across: bool) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|d| d.insert_temp(id.with("form_from"), (frame, rect, across)));
}

/// Where the bar or list `id` was drawn, if it was this frame or the one before.
fn noted_list(ctx: &egui::Context, id: egui::Id) -> Option<(egui::Rect, bool)> {
    let frame = ctx.cumulative_frame_nr();
    ctx.data(|d| d.get_temp::<(u64, egui::Rect, bool)>(id.with("form_from")))
        .filter(|(at, ..)| at + 1 >= frame)
        .map(|(_, rect, across)| (rect, across))
}

/// The id of the Canvas modeling bar.
#[cfg(test)]
pub(super) fn palette_id() -> egui::Id {
    CanvasBar::Modeling.id()
}

/// The id of the form floating over the Canvas view.
pub(super) fn form_id() -> egui::Id {
    egui::Id::unique("canvas_form")
}

/// The Canvas layout's two bars of tool groups, both shown at once: the drawing and
/// modeling tools, and the toolpaths (Matthew, 2026-11-27: "the modeling tool bar, and then
/// the tooling toolbar").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CanvasBar {
    Modeling,
    Toolpaths,
}

impl CanvasBar {
    pub const ALL: [Self; 2] = [Self::Modeling, Self::Toolpaths];

    /// Its bar's id.
    pub fn id(self) -> egui::Id {
        match self {
            Self::Modeling => egui::Id::unique("canvas_palette"),
            Self::Toolpaths => egui::Id::unique("canvas_toolpaths"),
        }
    }

    /// Its grip menu's actions, after the toolbars' prefix.
    fn action(self) -> &'static str {
        match self {
            Self::Modeling => PALETTE,
            Self::Toolpaths => TOOLPATHS_BAR,
        }
    }

    /// Its name, said when its grip is pointed at.
    fn name(self) -> String {
        match self {
            Self::Modeling => tr!("layouts-canvas-palette"),
            Self::Toolpaths => tr!("layouts-canvas-toolpaths-bar"),
        }
    }
}

/// A floating box's frame: a window's look, without its title bar.
fn floating(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::window(ui.style()).inner_margin(ui.spacing().item_spacing.y)
}

impl CutCraftApp {
    /// Canvas: a thin header (Find a Tool, and Favorites, Gadgets and your own toolbars'
    /// lists), then floating boxes over the view: the modeling bar of tool groups on the
    /// left and the toolpaths bar on the right, each with its flyout, the open form beside
    /// the toolpaths bar, and chips along the foot that open Sheets, Layers, Toolpaths and
    /// the rest. Nothing swaps one bar for another (Matthew, 2026-11-27).
    pub(super) fn canvas_layout(&mut self, ui: &mut egui::Ui) {
        if self.header_in_menu_bar(ui.ctx()).is_none() {
            egui::Panel::top("canvas_header").show(ui, |ui| self.canvas_header(ui));
        }
        let row = ui.spacing().interact_size.y;
        let margin = ui.spacing().item_spacing.y;
        // the bars snapped to a side, the modeling and toolpaths bars first, then the rest;
        // where they start, under the view's own bar (2D / 3D, the split, sheet and layer,
        // snapping)
        let mut bars = Room::new(ui.available_rect_before_wrap());
        let first = ui.available_rect_before_wrap();
        let shown = self.canvas_bars();
        let mut rects = [None; 2];
        for (n, &bar) in CanvasBar::ALL.iter().enumerate() {
            if shown.contains(&bar) && matches!(self.canvas_place(bar), Place::Snapped { .. }) {
                let start = Self::canvas_bar_start(ui, bar, first);
                let before = self.open_form_id();
                rects[n] = self.canvas_bar(ui, &mut bars, bar, start);
                self.form_picked(before, bar.id());
            }
        }
        self.placed_bars(ui, &mut bars, 4.0 * TOOL_ICON_ROWS * row);
        // the room the view has, under the header and the snapped bars, over the status bar
        let room = ui.available_rect_before_wrap();
        let top = room.top() + 2.0 * row + 3.0 * margin;
        for (n, &bar) in CanvasBar::ALL.iter().enumerate() {
            if shown.contains(&bar) && !matches!(self.canvas_place(bar), Place::Snapped { .. }) {
                // past any bar snapped to a side, which may have pushed the view over
                let start = Self::canvas_bar_start(ui, bar, room);
                let before = self.open_form_id();
                rects[n] = self.canvas_bar(ui, &mut bars, bar, start);
                self.form_picked(before, bar.id());
            }
        }
        self.canvas_bar_rects = rects;
        let [modeling, _] = rects;
        // a header list (Favorites, Gadgets, a toolbar of your own) floats beside the
        // modeling bar on the left, never over it
        let beside = modeling
            .filter(|r| r.center().x < room.center().x)
            .map_or(room.left(), |r| r.right());
        let left = egui::pos2(beside + margin, top);
        let tab = RIBBON_TABS[self.ribbon_tab];
        let before = self.open_form_id();
        let header = if self.toolbars.ribbon.is_some() {
            let frame = floating(ui);
            self.canvas_toolbar(ui, left, frame)
        } else if tab == FAVOURITES_TAB || tab == GADGETS {
            Some(self.canvas_flyout(
                ui,
                left,
                egui::Align2::LEFT_TOP,
                tab,
                &self.canvas_list(tab),
            ))
        } else {
            None
        };
        if let Some(rect) = header {
            note_list(ui.ctx(), header_list_id(), rect, false);
        }
        self.form_picked(before, header_list_id());
        // a form opened another way than from a bar or list (its shortcut, Find a Tool)
        if self.open_form_id() != self.canvas.form_for {
            self.canvas.form_for = self.open_form_id();
            self.canvas.form_from = None;
        }
        if self.form.is_some() {
            let toolpath = self.form.as_ref().is_some_and(|f| f.kind.is_toolpath());
            let width = super::DESIGN_PANEL_WIDTHS * ui.spacing().interact_size.x;
            // stuck to the bar or list the tool was picked from, on the side facing the
            // window's middle, flipping as the bar crosses it: beside a bar running down with
            // the tops level, under or over one turned across with the left ends level
            // (Matthew, 2026-11-30); a tool opened another way by the bar its kind is on
            // (Matthew, 2026-12-03)
            let own = if toolpath {
                CanvasBar::Toolpaths
            } else {
                CanvasBar::Modeling
            };
            let from = match self.options.general.canvas_form_beside {
                CanvasFormBeside::TheToolpathsBar => Some(CanvasBar::Toolpaths.id()),
                CanvasFormBeside::WhereItWasPicked => self.canvas.form_from,
            };
            let beside = from
                .and_then(|id| noted_list(ui.ctx(), id))
                // opened another way, or what it came from is hidden now: the bar its kind
                // is on
                .or_else(|| noted_list(ui.ctx(), own.id()));
            let (beside, across) = beside.map_or((None, false), |(r, a)| (Some(r), a));
            let window = ui.ctx().content_rect();
            let (at, pivot, most) = form_place(beside, across, window, room, top, row, margin);
            // as tall as the tab shown needs, up to the room there is, scrolling only past
            // that; a new form opens at the share kept for one until it is measured
            let fits = |h: f32| h.clamp(FORM_FEWEST_ROWS * row, most.max(FORM_FEWEST_ROWS * row));
            let height = super::form_panel::fitted_height(ui.ctx()).map_or(FORM_SHARE * most, fits);
            egui::Area::new(form_id())
                .pivot(pivot)
                .fixed_pos(at)
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    floating(ui).show(ui, |ui| {
                        powerwhittle_bug_report::mark(ui, "Canvas form");
                        ui.set_width(width);
                        ui.set_height(height);
                        self.form_panel(ui);
                    });
                });
            // another tab, or a block opened or closed: drawn again at its new height before
            // it is shown, so it never shows a frame at the old one
            if let Some(wanted) = super::form_panel::fitted_height(ui.ctx())
                && (fits(wanted) - height).abs() > 0.5
            {
                ui.ctx().request_discard("form height");
            }
        }
        self.canvas_chips(ui, room);
    }

    /// The open form's tool.
    pub(super) fn open_form_id(&self) -> Option<&'static str> {
        self.form.as_ref().map(|f| f.id)
    }

    /// After the bar or list `from` was drawn: a form it opened (another than `before`)
    /// floats beside it.
    pub(super) fn form_picked(&mut self, before: Option<&'static str>, from: egui::Id) {
        let now = self.open_form_id();
        if now.is_some() && now != before {
            self.canvas.form_for = now;
            self.canvas.form_from = Some(from);
        }
    }

    /// The Canvas bars shown: Options ▸ General can hide either.
    fn canvas_bars(&self) -> Vec<CanvasBar> {
        let general = &self.options.general;
        CanvasBar::ALL
            .into_iter()
            .filter(|bar| match bar {
                CanvasBar::Modeling => general.canvas_modeling_bar,
                CanvasBar::Toolpaths => general.canvas_toolpaths_bar,
            })
            .collect()
    }

    /// Where Canvas bar `bar` sits (right-click its grip to move it).
    pub(super) fn canvas_place(&self, bar: CanvasBar) -> Place {
        match bar {
            CanvasBar::Modeling => self.options.canvas_palette,
            CanvasBar::Toolpaths => self.options.canvas_toolpaths,
        }
    }

    /// Where Canvas bar `bar` is kept, to move it.
    pub(super) fn canvas_place_mut(&mut self, bar: CanvasBar) -> &mut Place {
        match bar {
            CanvasBar::Modeling => &mut self.options.canvas_palette,
            CanvasBar::Toolpaths => &mut self.options.canvas_toolpaths,
        }
    }

    /// Where Canvas bar `bar` starts in `room` until it is moved: the modeling bar at the top
    /// left, the toolpaths bar at the top right, each under the view's own bar.
    fn canvas_bar_start(ui: &egui::Ui, bar: CanvasBar, room: egui::Rect) -> egui::Pos2 {
        let row = ui.spacing().interact_size.y;
        let margin = ui.spacing().item_spacing.y;
        let top = room.top() + 2.0 * row + 3.0 * margin;
        match bar {
            CanvasBar::Modeling => egui::pos2(room.left() + margin, top),
            CanvasBar::Toolpaths => {
                let width = ui
                    .ctx()
                    .memory(|m| m.area_rect(bar.id()))
                    .map_or(0.0, |r| r.width());
                egui::pos2(room.right() - margin - width, top)
            }
        }
    }

    /// The header: the tabs, then on the right the Find a Tool box.
    fn canvas_header(&mut self, ui: &mut egui::Ui) {
        powerwhittle_bug_report::mark(ui, "Canvas header");
        ui.horizontal(|ui| {
            if self.tab_row(ui, true) {
                self.canvas.group = None;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.canvas_search(ui);
            });
        });
    }

    /// `room` narrowed past the Canvas layout's modeling and toolpaths bars (none in other
    /// layouts) where one lies beside the band `line` of it, `gap` clear: a bar on the left
    /// half pushes its left edge right, one on the right half its right edge left. The views'
    /// own buttons and the view cube go in what is left, so a bar never covers them.
    pub(super) fn clear_of_canvas_bars(
        &self,
        mut room: egui::Rect,
        line: egui::Rangef,
        gap: f32,
    ) -> egui::Rect {
        for bar in self.canvas_bar_rects.into_iter().flatten() {
            if !bar.y_range().intersects(line) {
                continue;
            }
            if bar.center().x < room.center().x {
                room.min.x = room.min.x.max(bar.right() + gap);
            } else {
                room.max.x = room.max.x.min(bar.left() - gap);
            }
        }
        room
    }

    /// The header's Find a Tool box (Ctrl+K puts the keyboard in it): the tools whose names
    /// hold what is typed drop down under it; a click runs one, Enter the first, Escape
    /// clears it.
    pub(super) fn canvas_search(&mut self, ui: &mut egui::Ui) {
        let row = ui.spacing().interact_size.y;
        let mut text = self.search.clone().unwrap_or_default();
        let hint = self.named_with_keys(ui.ctx(), tr!("layouts-canvas-find"), "find_tool");
        let edit = ui.add(
            egui::TextEdit::singleline(&mut text)
                .hint_text(hint)
                .desired_width(SEARCH_ROWS * row),
        );
        // Ctrl+K opened it empty: the keyboard goes to the box
        if self.search.as_deref() == Some("") && !edit.has_focus() && !edit.lost_focus() {
            edit.request_focus();
        }
        if edit.changed() || edit.gained_focus() {
            self.search = Some(text.clone());
        }
        if edit.lost_focus() && text.is_empty() {
            self.search = None;
        }
        if text.trim().is_empty() || self.search.is_none() {
            return;
        }
        let matches = self.search_matches(&text);
        if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(&(id, _)) = matches.first() {
                self.search = None;
                self.invoke(ui.ctx(), id);
            }
            return;
        }
        let below = edit.rect.left_bottom();
        let ids: Vec<&'static str> = matches.iter().map(|&(id, _)| id).collect();
        egui::Area::new(egui::Id::unique("canvas_search_results"))
            .order(egui::Order::Foreground)
            .fixed_pos(below)
            .show(ui.ctx(), |ui| {
                floating(ui).show(ui, |ui| {
                    powerwhittle_bug_report::mark(ui, "Canvas find results");
                    // at least as wide as the find box, wider for a longer name
                    ui.set_min_width(edit.rect.width());
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    if ids.is_empty() {
                        ui.weak(tr!("layouts-no-tool-has-that-in"));
                    }
                    // each with its ☆, to add it to Favorites straight from here
                    let mut starred = None;
                    let picked = egui::ScrollArea::vertical()
                        .max_height(10.0 * row)
                        .show(ui, |ui| {
                            let mut picked = false;
                            for id in &ids {
                                ui.horizontal(|ui| {
                                    starred = self.favourite_star(ui, id).or(starred.take());
                                    picked |= self.tool_rows(ui, &[id]);
                                });
                            }
                            picked
                        })
                        .inner;
                    if let Some(action) = starred {
                        self.invoke(ui.ctx(), &action);
                    }
                    if picked {
                        self.search = None;
                    }
                });
            });
    }

    /// Brings the browser's `tab` (one of `INSPECTOR_TABS`) forward: in the Rail and Ribbon
    /// layouts' browser, and in Canvas as that chip's open list.
    pub(super) fn show_inspector_tab(&mut self, tab: &str) {
        if let Some(i) = INSPECTOR_TABS.iter().position(|&t| t == tab) {
            self.inspector_tab = i;
            if self.options.general.layout == WindowLayout::Canvas {
                self.canvas.chip = Some(i);
            }
        }
    }

    /// The modeling bar's groups with a tool for this machine: the drawing then the
    /// modeling tools.
    #[cfg(test)]
    pub(super) fn canvas_groups(&self) -> Vec<gui::ToolGroup> {
        self.canvas_groups_of(CanvasBar::Modeling)
    }

    /// Canvas bar `bar`'s groups with a tool for this machine.
    pub(super) fn canvas_groups_of(&self, bar: CanvasBar) -> Vec<gui::ToolGroup> {
        let groups = match bar {
            CanvasBar::Modeling => self.toolbar.all_design_groups(),
            CanvasBar::Toolpaths => self.toolbar.toolpath_groups.clone(),
        };
        groups
            .into_iter()
            .filter(|group| group.tools.iter().any(|id| self.has_button(id)))
            .collect()
    }

    /// Favorites' or Gadgets' tools for this machine, listed with no palette. Favorites keep
    /// another way to draw a shape picked for them, as in every layout.
    fn canvas_list(&self, tab: &str) -> Vec<&'static str> {
        let tools = if tab == GADGETS {
            self.gadget_tools()
        } else {
            self.tool_model().every_favourite(&self.options.favourites)
        };
        tools.into_iter().filter(|id| self.offered(id)).collect()
    }

    /// Canvas bar `bar`: one icon for each group, down its column (or across, snapped to
    /// the top or the foot, or turned); a click lists that group's tools beside it, another
    /// click closes the list. A bar like any other: its grip moves it, snaps it, locks it
    /// or turns it (Options keep where). Where it was drawn.
    fn canvas_bar(
        &mut self,
        ui: &mut egui::Ui,
        bars: &mut Room,
        which: CanvasBar,
        start: egui::Pos2,
    ) -> Option<egui::Rect> {
        let groups = self.canvas_groups_of(which);
        let row = ui.spacing().interact_size.y;
        let edge = TOOL_ICON_ROWS * row;
        let hover = self.options.general.canvas_flyouts == CanvasFlyouts::OnHover;
        // down to just above the chips at the foot; a window too short for every group
        // goes on to more columns
        let room = (ui.ctx().content_rect().bottom() - start.y - 3.0 * row).max(edge);
        let per_column = palette_rows(room, edge + ui.spacing().item_spacing.y);
        let place = self.canvas_place(which);
        let menu = crate::bars::menu(
            &place,
            &format!("{}{}", crate::custom_toolbars::ACTION, which.action()),
            None,
        );
        let name = which.name();
        let id = which.id();
        let mut contents = |app: &mut Self, ui: &mut egui::Ui, across: bool| {
            app.palette_icons(ui, &groups, across, per_column, edge, hover);
        };
        let bar = Bar {
            id,
            name: &name,
            menu: &menu,
        };
        let shown = match place {
            Place::Snapped { side } => self.snapped_bar(ui, bars, &bar, side, &mut contents),
            Place::Floating(floating) => {
                self.floating_bar(ui.ctx(), &bar, floating, start, &mut contents)
            }
            // these bars have no tab of their own; one put there floats
            Place::Layout => {
                *self.canvas_place_mut(which) = Place::column();
                return None;
            }
        };
        if let Some(action) = shown.action {
            self.toolbars.pending = Some(action);
        }
        if let Some(moved) = shown.moved {
            *self.canvas_place_mut(which) = Place::Floating(moved);
            self.save_options();
        }
        let bar = shown.rect?;
        let Some(group) = self
            .canvas
            .group
            .and_then(|name| groups.iter().find(|g| g.name == name))
        else {
            return Some(bar);
        };
        let tools = group.with_dividers(|id| self.has_button(id));
        // beside the bar on the side facing the window's middle, as everything opened from
        // a bar is
        let gap = ui.spacing().item_spacing.x;
        let window = ui.ctx().content_rect();
        let (mut at, pivot) = crate::bars::toward_centre(bar, place.runs_across(), window, gap);
        // level with the group's own icon, not the bar's first: the pointer goes straight
        // across to it without passing over the other groups (#1035); a list too long for
        // the room below is kept in the window by its area
        if let Some(icon) = self.canvas.group_icon.filter(|i| bar.contains_rect(*i)) {
            if place.runs_across() {
                at.x = icon.left();
            } else {
                at.y = icon.top();
            }
        }
        let list = self.canvas_flyout(ui, at, pivot, group.name, &tools);
        let near = |rect: egui::Rect, at: egui::Pos2| rect.expand(2.0 * gap).contains(at);
        let away = |at: egui::Pos2| !near(bar, at) && !near(list, at);
        if self.canvas.kept {
            // a clicked-open list closes on a click away from it and the palette
            if ui.input(|i| i.pointer.primary_pressed())
                && let Some(at) = ui.input(|i| i.pointer.interact_pos())
                && away(at)
                && !egui::Popup::is_any_open(ui.ctx())
            {
                self.canvas.group = None;
            }
        } else if hover
            // on hover, the list closes once the pointer moves away from both it and the
            // palette; not while a drag begun on them (the list's scroll bar) goes on (#1145)
            && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO && !i.pointer.any_down())
            && let Some(at) = ui.ctx().pointer_hover_pos()
            && away(at)
            && !egui::Popup::is_any_open(ui.ctx())
        {
            self.canvas.group = None;
        }
        Some(bar)
    }

    /// The palette's group icons, in columns `per_column` long running down, or in one row
    /// across; pointing at one (or clicking, Options ▸ General ▸ Canvas tool lists open)
    /// lists its tools.
    fn palette_icons(
        &mut self,
        ui: &mut egui::Ui,
        groups: &[gui::ToolGroup],
        across: bool,
        per_column: usize,
        edge: f32,
        hover: bool,
    ) {
        let lines: Vec<&[gui::ToolGroup]> = if across {
            vec![groups]
        } else {
            groups.chunks(per_column).collect()
        };
        let line = |app: &mut Self, ui: &mut egui::Ui, column: &[gui::ToolGroup]| {
            for group in column {
                let name = group_name(group.name);
                let icon = group
                    .tools
                    .iter()
                    .find_map(|&id| app.icons.find(app.explicit_icon(id), id));
                let button = match icon {
                    Some(path) => egui::Button::image(
                        app.icons
                            .image(path)
                            .fit_to_exact_size(egui::vec2(edge, edge)),
                    ),
                    None => {
                        egui::Button::new(name.as_str()).wrap_mode(egui::TextWrapMode::Truncate)
                    }
                }
                .min_size(egui::vec2(edge, edge))
                .selected(app.canvas.group == Some(group.name));
                let response = ui.add(button);
                // on hover the list beside it names the group
                let response = if hover {
                    response
                } else {
                    response.on_hover_hint(&name)
                };
                if let Some(action) = app.group_menu_on(&response, group.name) {
                    app.invoke(ui.ctx(), &action);
                }
                if response.clicked() {
                    // a click keeps the list open; on the open one, it closes it
                    let open = app.canvas.group == Some(group.name);
                    let closing = open && (!hover || app.canvas.kept);
                    app.canvas.group = (!closing).then_some(group.name);
                    app.canvas.kept = !closing;
                    app.canvas.passing = None;
                    app.canvas.shut = closing.then_some(group.name);
                } else if !response.hovered() {
                    if app.canvas.shut == Some(group.name) {
                        app.canvas.shut = None;
                    }
                } else if hover && app.canvas.shut != Some(group.name) {
                    app.point_at_group(ui, group.name);
                }
                if app.canvas.group == Some(group.name) {
                    app.canvas.group_icon = Some(response.rect);
                }
                // one list open at a time: a group's closes the header's
                if app.canvas.group.is_some() {
                    app.close_header_list();
                }
            }
        };
        if across {
            ui.horizontal(|ui| line(self, ui, groups));
        } else {
            ui.horizontal_top(|ui| {
                for column in lines {
                    ui.vertical(|ui| line(self, ui, column));
                }
            });
        }
    }

    /// On hover, the pointer over group `name`'s icon: its list opens, unless another's is
    /// kept open by a click, or the pointer is only crossing it on its way to the open list
    /// (#1146), where resting on it a moment opens it all the same.
    fn point_at_group(&mut self, ui: &egui::Ui, name: &'static str) {
        let Some(at) = ui.ctx().pointer_hover_pos() else {
            return;
        };
        let open = self.canvas.group;
        if open == Some(name) || open.is_none() {
            if open.is_none() {
                self.canvas.kept = false;
            }
            self.canvas.group = Some(name);
            self.canvas.aim_from = Some(at);
            self.canvas.passing = None;
            return;
        }
        if self.canvas.kept {
            return;
        }
        let list = ui
            .ctx()
            .memory(|m| m.area_rect(egui::Id::unique("canvas_flyout")));
        let heading = self
            .canvas
            .aim_from
            .zip(list)
            .is_some_and(|(from, list)| heading_for(from, list, at));
        let now = ui.input(|i| i.time);
        let since = match self.canvas.passing {
            Some((passing, since)) if passing == name => since,
            _ => now,
        };
        if heading && now - since < REST_TO_OPEN {
            self.canvas.passing = Some((name, since));
            #[expect(clippy::cast_possible_truncation, reason = "a fraction of a second")]
            let left = (REST_TO_OPEN - (now - since)) as f32;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f32(left.max(0.0)));
            return;
        }
        self.canvas.group = Some(name);
        self.canvas.aim_from = Some(at);
        self.canvas.passing = None;
    }

    /// A list of tools by icon and name, floating at `at` under its name, as big as what it
    /// lists; with General ▸ Hint box in pop-out lists, the pointed-at tool's guidance beside
    /// them (pointing at a tool shows it anyway). Picking one closes the list. Where it was
    /// drawn.
    fn canvas_flyout(
        &mut self,
        ui: &mut egui::Ui,
        at: egui::Pos2,
        pivot: egui::Align2,
        name: &str,
        tools: &[&'static str],
    ) -> egui::Rect {
        let row = ui.spacing().interact_size.y;
        let hint_box = self.options.general.canvas_hint_box;
        let width = if hint_box {
            super::DESIGN_PANEL_WIDTHS * ui.spacing().interact_size.x * 0.6
        } else {
            0.0
        };
        // every group shares one list, which would keep the last group's size: a group
        // with longer names would be cut short, so a new group (or hint box) measures afresh
        let id = egui::Id::unique("canvas_flyout");
        let showing = (name.to_owned(), hint_box);
        let changed = ui.ctx().data_mut(|d| {
            let last = d.get_temp_mut_or_default::<(String, bool)>(id.with("shows"));
            let changed = *last != showing;
            *last = showing;
            changed
        });
        let shown = egui::Area::new(id)
            .sizing_pass(changed)
            .pivot(pivot)
            .fixed_pos(at)
            .show(ui.ctx(), |ui| {
                floating(ui).show(ui, |ui| {
                    powerwhittle_bug_report::mark(ui, "Canvas flyout");
                    let title = |ui: &mut egui::Ui| {
                        ui.strong(group_name(name));
                    };
                    let picked = super::chrome::titled(ui, title, |ui| {
                        if tools.is_empty() {
                            ui.weak(tr!("bars-favourites-empty"));
                        }
                        // every tool shows: down to the chips, then on to another column
                        // opening upward (from a palette at the foot) it has the room above
                        let room = if pivot.y() == egui::Align::Max {
                            at.y - ui.ctx().content_rect().top() - 5.0 * row
                        } else {
                            ui.ctx().content_rect().bottom() - ui.cursor().top() - 3.0 * row
                        };
                        let per_column =
                            palette_rows(room, 1.7 * row + ui.spacing().item_spacing.y);
                        // more columns than the window is wide scroll sideways
                        let across = ui.ctx().content_rect().right()
                            - ui.cursor().left()
                            - width
                            - 4.0 * ui.spacing().item_spacing.x
                            - 2.0 * row;
                        let columns = |ui: &mut egui::Ui, app: &mut Self| {
                            egui::ScrollArea::horizontal()
                                .max_width(across.max(row))
                                .show(ui, |ui| {
                                    ui.horizontal_top(|ui| {
                                        // names keep to one line, however far the columns go
                                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                        let mut picked = false;
                                        for column in tools.chunks(per_column) {
                                            ui.vertical(|ui| {
                                                picked |= app.tool_rows(ui, column);
                                            });
                                        }
                                        picked
                                    })
                                    .inner
                                })
                                .inner
                        };
                        if hint_box {
                            super::chrome::beside(ui, self, columns, |ui, app| {
                                ui.vertical(|ui| {
                                    ui.set_width(width);
                                    app.tip_contents(ui);
                                });
                            })
                        } else {
                            columns(ui, self)
                        }
                    });
                    if picked {
                        self.canvas.group = None;
                    }
                });
            });
        shown.response.rect
    }

    /// The chips along the view's foot, one for each of the job's lists; a click opens that
    /// list floating above them, another click closes it.
    fn canvas_chips(&mut self, ui: &mut egui::Ui, room: egui::Rect) {
        let margin = ui.spacing().item_spacing.y;
        let foot = room.left_bottom() + egui::vec2(margin, -margin);
        let chips = egui::Area::new(egui::Id::unique("canvas_chips"))
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(foot)
            .show(ui.ctx(), |ui| {
                ui.horizontal(|ui| {
                    powerwhittle_bug_report::mark(ui, "Canvas chips");
                    for (i, tab) in INSPECTOR_TABS.iter().enumerate() {
                        let open = self.canvas.chip == Some(i);
                        let chip = egui::Button::new(page_tab_name(tab))
                            .corner_radius(ui.spacing().interact_size.y / 2.0)
                            .selected(open);
                        if ui
                            .add(chip)
                            .on_hover_hint(tr!("layouts-canvas-chip", list = page_tab_name(tab)))
                            .clicked()
                        {
                            self.canvas.chip = (!open).then_some(i);
                        }
                    }
                });
            });
        let Some(i) = self.canvas.chip else {
            return;
        };
        let width = super::DESIGN_PANEL_WIDTHS * ui.spacing().interact_size.x;
        let height = LIST_SHARE * room.height();
        let above = chips.response.rect.left_top() - egui::vec2(0.0, margin);
        egui::Area::new(egui::Id::unique("canvas_list"))
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(above)
            .show(ui.ctx(), |ui| {
                floating(ui).show(ui, |ui| {
                    powerwhittle_bug_report::mark(ui, "Canvas list");
                    ui.set_width(width);
                    // as tall as its list, up to its share; the toolpath list fills it
                    if INSPECTOR_TABS[i] == "Toolpaths" {
                        ui.set_height(height);
                    } else {
                        ui.set_max_height(height);
                    }
                    self.inspector_tab = i;
                    self.browser_list(ui, INSPECTOR_TABS[i]);
                });
            });
    }
}

/// How many palette groups go down a column `room` high, each `step` tall: all that fit,
/// at least one.
/// Where the Canvas form goes: stuck to the toolpaths bar (`bar`, turned `across` or not)
/// on the side facing `window`'s middle ([`crate::bars::toward_centre`]), or at the top
/// right of `room` without one; never above `top` (under the view's own bar) and never with
/// fewer than its fewest rows of room. The point pinned, the form's corner pinned there,
/// and how tall it may grow.
fn form_place(
    bar: Option<egui::Rect>,
    across: bool,
    window: egui::Rect,
    room: egui::Rect,
    top: f32,
    row: f32,
    gap: f32,
) -> (egui::Pos2, egui::Align2, f32) {
    let fewest = FORM_FEWEST_ROWS * row;
    let Some(bar) = bar else {
        return (
            egui::pos2(room.right() - gap, top),
            egui::Align2::RIGHT_TOP,
            room.bottom() - top,
        );
    };
    let (at, pivot) = crate::bars::toward_centre(bar, across, window, gap);
    if pivot.y() == egui::Align::Max {
        // over a bar turned across in the lower half, growing up to the view's own bar
        let foot = at.y.max(top + fewest);
        (egui::pos2(at.x, foot), pivot, foot - top)
    } else {
        let head = at.y.clamp(top, (room.bottom() - fewest).max(top));
        (egui::pos2(at.x, head), pivot, room.bottom() - head)
    }
}

fn palette_rows(room: f32, step: f32) -> usize {
    // whole groups only; the float is small and positive
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rows = (room / step.max(1.0)).floor().max(1.0) as usize;
    rows
}

/// How long, in seconds, the pointer rests on another group crossed on the way to the open
/// list before that group's list opens instead.
const REST_TO_OPEN: f64 = 0.3;

/// Whether the pointer, now `at`, is heading from `from` (on the open group's icon) for
/// `list`: inside the triangle from `from` to the list's facing edge.
fn heading_for(from: egui::Pos2, list: egui::Rect, at: egui::Pos2) -> bool {
    let (a, b) = if list.left() >= from.x {
        (list.left_top(), list.left_bottom())
    } else if list.right() <= from.x {
        (list.right_top(), list.right_bottom())
    } else if list.top() >= from.y {
        (list.left_top(), list.right_top())
    } else {
        (list.left_bottom(), list.right_bottom())
    };
    let side = |p: egui::Pos2, q: egui::Pos2| (q - p).x * (at - p).y - (q - p).y * (at - p).x;
    let (d1, d2, d3) = (side(from, a), side(a, b), side(b, from));
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive)
}

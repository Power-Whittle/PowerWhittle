//! The Canvas window layout: the whole window is the drawing. A thin header holds the
//! tabs and a Find a Tool box; the tools, the open tool's form and the job's lists float
//! over the view (`docs/superpowers/specs/2026-11-24-shared-tool-model-design.md`).

use super::bars::{Bar, Room};
use super::custom_toolbars::{FAVOURITES_TAB, PALETTE, TOOLPATHS_BAR};
use super::installed::GADGETS;
use super::{CutCraftApp, INSPECTOR_TABS, RIBBON_TABS, TOOL_ICON_ROWS, egui, gui};
use crate::bars::Place;
use crate::options::{CanvasFlyouts, WindowLayout};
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct CanvasState {
    pub group: Option<&'static str>,
    pub chip: Option<usize>,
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
    /// Canvas: a thin header (Find a Tool, and Favourites, Gadgets and your own toolbars'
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
                rects[n] = self.canvas_bar(ui, &mut bars, bar, start);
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
                rects[n] = self.canvas_bar(ui, &mut bars, bar, start);
            }
        }
        let [modeling, toolpaths] = rects;
        // a header list (Favourites, Gadgets, a toolbar of your own) floats beside the
        // modeling bar on the left, never over it
        let beside = modeling
            .filter(|r| r.center().x < room.center().x)
            .map_or(room.left(), |r| r.right());
        let left = egui::pos2(beside + margin, top);
        let tab = RIBBON_TABS[self.ribbon_tab];
        if self.toolbars.ribbon.is_some() {
            let frame = floating(ui);
            self.canvas_toolbar(ui, left, frame);
        } else if tab == FAVOURITES_TAB || tab == GADGETS {
            let _ = self.canvas_flyout(
                ui,
                left,
                egui::Align2::LEFT_TOP,
                tab,
                &self.canvas_list(tab),
            );
        }
        if self.form.is_some() {
            let width = super::DESIGN_PANEL_WIDTHS * ui.spacing().interact_size.x;
            // stuck to the toolpaths bar on the side facing the window's middle, flipping as
            // the bar crosses it: beside a bar running down with the tops level, under or
            // over one turned across with the left ends level (Matthew, 2026-11-30)
            let across = self.canvas_place(CanvasBar::Toolpaths).runs_across();
            let window = ui.ctx().content_rect();
            let (at, pivot, most) = form_place(toolpaths, across, window, room, top, row, margin);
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
                    ui.set_width(edit.rect.width());
                    if ids.is_empty() {
                        ui.weak(tr!("layouts-no-tool-has-that-in"));
                    }
                    let picked = egui::ScrollArea::vertical()
                        .max_height(10.0 * row)
                        .show(ui, |ui| self.tool_rows(ui, &ids))
                        .inner;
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

    /// Favourites' or Gadgets' tools for this machine, listed with no palette. Favourites keep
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
        let tools: Vec<&'static str> = group
            .tools
            .iter()
            .copied()
            .filter(|id| self.has_button(id))
            .collect();
        // beside the bar on the side facing the window's middle, as everything opened from
        // a bar is
        let gap = ui.spacing().item_spacing.x;
        let window = ui.ctx().content_rect();
        let (at, pivot) = crate::bars::toward_centre(bar, place.runs_across(), window, gap);
        let list = self.canvas_flyout(ui, at, pivot, group.name, &tools);
        // on hover, the list closes once the pointer moves away from both it and the palette
        let near = |rect: egui::Rect, at: egui::Pos2| rect.expand(2.0 * gap).contains(at);
        if hover
            && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
            && let Some(at) = ui.ctx().pointer_hover_pos()
            && !near(bar, at)
            && !near(list, at)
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
                if hover && response.hovered() {
                    app.canvas.group = Some(group.name);
                } else if response.clicked() {
                    app.canvas.group =
                        (hover || app.canvas.group != Some(group.name)).then_some(group.name);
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
        let shown = egui::Area::new(egui::Id::unique("canvas_flyout"))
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

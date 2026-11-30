//! Bringing a place in the window into sight the way a person gets there: a tool's button on
//! the Ribbon tab that holds it, its group's list opened when the tool is not among the
//! group's icons; a row of a list (a layer, a sheet, a component, a toolpath), or the list's
//! own tab, in the browser with that list open. The help's step pictures and the How-to
//! suite show each step's place so ([`super::help_pictures::set_up`]), in whatever layout
//! the window has.

use super::installed::GADGETS;
use super::{CutCraftApp, INSPECTOR_TABS, RIBBON_TABS};
use crate::options::WindowLayout;

/// The Ribbon tabs a tool is looked for on, in order, after the one shown: those holding tool
/// groups, then the installed gadgets and add-ons.
const TOOL_TABS: [&str; 4] = ["Design", "Model", "Toolpaths", GADGETS];

/// The tools whose button is in one of the browser's lists rather than in a tool group, and
/// that list (`INSPECTOR_TABS`).
const LIST_TOOLS: [(&str, &str); 4] = [
    ("add_sheet", "Sheets"),
    ("add_layer", "Layers"),
    ("reorder_layer", "Layers"),
    ("reorder_component", "Components"),
];

/// The browser list (`INSPECTOR_TABS`) holding the places named with each start
/// ([`crate::marks`]): its rows, and the toolpath list's own buttons.
const LIST_ROWS: [(&str, &str); 7] = [
    ("sheet:", "Sheets"),
    ("layer:", "Layers"),
    ("component:", "Components"),
    ("level:", "Components"),
    ("group:", "Components"),
    ("toolpath", "Toolpaths"),
    ("button:toolpaths_", "Toolpaths"),
];

/// The browser list holding the place called `name`, if a list holds it: a list's own tab
/// (`list:<name>`) is shown with that list open, as a click on it leaves it.
pub(super) fn list_holding(name: &str) -> Option<&'static str> {
    if let Some(list) = name.strip_prefix("list:") {
        return INSPECTOR_TABS.iter().copied().find(|&t| t == list);
    }
    let tool = name.strip_prefix("tool:");
    LIST_TOOLS
        .iter()
        .find(|(id, _)| tool == Some(*id))
        .or_else(|| LIST_ROWS.iter().find(|(start, _)| name.starts_with(start)))
        .map(|&(_, list)| list)
}

impl CutCraftApp {
    /// Brings the place called `name` ([`crate::marks`]: `tool:<id>`, `layer:<name>`,
    /// `toolpath:<name>`…) into sight as a person would get to it: a list's row or button
    /// with the browser open on that list (Ribbon, Rail, Canvas); a tool on the Ribbon tab
    /// that holds it, its group's list opened next frame when it is not among the icons, or
    /// on the Classic page's sub-tab where it lives (as Find Tool shows a tool picked).
    pub(super) fn reveal(&mut self, name: &str) {
        let layout = self.options.general.layout;
        if let Some(list) = list_holding(name) {
            if layout != WindowLayout::Classic {
                self.show_inspector_tab(list);
            }
            return;
        }
        let Some(id) = name.strip_prefix("tool:") else {
            return;
        };
        match layout {
            WindowLayout::Ribbon => self.reveal_on_ribbon(id),
            WindowLayout::Classic => self.show_subtab_of(id),
            WindowLayout::Rail | WindowLayout::Canvas => {}
        }
    }

    /// The Ribbon on the tab holding tool `id` (the one shown, when it holds it too: an
    /// add-on's tool is on Gadgets as well as in its group), and its group's list to open next
    /// frame should the tool not be among its icons.
    fn reveal_on_ribbon(&mut self, id: &str) {
        let shown = (self.toolbars.ribbon.is_none()).then_some(RIBBON_TABS[self.ribbon_tab]);
        let tabs = shown.into_iter().chain(TOOL_TABS);
        let found = tabs.filter(|t| TOOL_TABS.contains(t)).find_map(|tab| {
            let tools = if tab == GADGETS {
                self.gadget_tools()
            } else {
                let at = RIBBON_TABS.iter().position(|t| *t == tab)?;
                let (groups, _) = self.ribbon_groups_of(at);
                groups
                    .iter()
                    .flat_map(|g| g.tools.iter().copied())
                    .collect()
            };
            Some((tab, tools.into_iter().find(|t| *t == id)?))
        });
        if let Some((tab, tool)) = found {
            self.ribbon_tab = RIBBON_TABS.iter().position(|t| *t == tab).unwrap_or(0);
            self.toolbars.ribbon = None;
            self.ribbon_unfold = Some(tool);
        }
    }
}

//! The groups Options ▸ Mouse and Shortcuts folds its actions into: moving the view, files,
//! editing, the three tabs' tools, the machine, and the windows and help. Each action's group
//! comes from where it already sits: a tool from its Ribbon tab, anything else from its menu,
//! so a new tool or menu item finds its group by itself.

use crate::gui::{Menu, MenuItem, MenuSystem, ToolGroup, Toolbar};

/// One fold of the shortcut list, in the order the page shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum ShortcutGroup {
    /// Panning, zooming and the 2D and 3D views.
    View,
    /// New, Open, Save, importing and exporting.
    File,
    /// Undo, the clipboard, picking and deleting.
    Edit,
    /// The Drawing tab's tools.
    Drawing,
    /// The Modeling tab's tools.
    Modeling,
    /// The Toolpaths tab's tools.
    Toolpaths,
    /// The machine, its bits and its post processors.
    Machine,
    /// Options, the windows, gadgets and help.
    Windows,
}

impl ShortcutGroup {
    /// Every group, in the page's order.
    pub(crate) const ALL: [Self; 8] = [
        Self::View,
        Self::File,
        Self::Edit,
        Self::Drawing,
        Self::Modeling,
        Self::Toolpaths,
        Self::Machine,
        Self::Windows,
    ];

    /// The key of its name in `shortcuts-page.ftl`.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::View => "shortcuts-page-group-view",
            Self::File => "shortcuts-page-group-file",
            Self::Edit => "shortcuts-page-group-edit",
            Self::Drawing => "shortcuts-page-group-drawing",
            Self::Modeling => "shortcuts-page-group-modeling",
            Self::Toolpaths => "shortcuts-page-group-toolpaths",
            Self::Machine => "shortcuts-page-group-machine",
            Self::Windows => "shortcuts-page-group-windows",
        }
    }
}

/// The Ribbon groups whose tools are not tools of their tab: they go with the menus' groups.
const TAB_GROUPS_ELSEWHERE: &[(&str, ShortcutGroup)] = &[
    ("File Operations", ShortcutGroup::File),
    ("Import", ShortcutGroup::File),
    ("2D View Control", ShortcutGroup::View),
    ("Job and Bits", ShortcutGroup::Machine),
    ("Save for the Machine", ShortcutGroup::File),
];

/// The actions the Edit menu and the Drawing tab share that are editing, not drawing: they go
/// in Edit and select, ahead of the tab.
const EDITING: &[&str] = &[
    "undo",
    "redo",
    "cut",
    "copy",
    "paste",
    "paste_in_place",
    "delete",
    "select",
    "select_all",
    "edit_object",
    "node_edit",
];

/// The actions found only on right-click menus and in the lists (Layers, Sheets, Toolpaths,
/// Components), by a word of their id: the first that matches gives the group.
const BY_NAME: &[(&str, ShortcutGroup)] = &[
    ("toolpath", ShortcutGroup::Toolpaths),
    ("preview", ShortcutGroup::Toolpaths),
    ("recalculate", ShortcutGroup::Toolpaths),
    ("_layout", ShortcutGroup::View),
    ("split_", ShortcutGroup::View),
    ("component", ShortcutGroup::Modeling),
    ("level", ShortcutGroup::Modeling),
    ("3d_model", ShortcutGroup::Modeling),
    ("create_shape", ShortcutGroup::Modeling),
    ("shape_builder", ShortcutGroup::Modeling),
    ("clipart", ShortcutGroup::File),
    ("job_setup", ShortcutGroup::File),
    ("gadget", ShortcutGroup::Windows),
    ("layer", ShortcutGroup::Edit),
    ("sheet", ShortcutGroup::Edit),
    ("group", ShortcutGroup::Edit),
    ("show_hide", ShortcutGroup::Edit),
    ("properties", ShortcutGroup::Edit),
    ("delete_items", ShortcutGroup::Edit),
    ("other_side", ShortcutGroup::Edit),
    ("span_", ShortcutGroup::Drawing),
    ("_span", ShortcutGroup::Drawing),
    ("tangency", ShortcutGroup::Drawing),
    ("node", ShortcutGroup::Drawing),
    ("point", ShortcutGroup::Drawing),
    ("handle", ShortcutGroup::Drawing),
    ("_line", ShortcutGroup::Drawing),
    ("vector", ShortcutGroup::Drawing),
    ("direction", ShortcutGroup::Drawing),
    ("break_text", ShortcutGroup::Drawing),
    ("snapping", ShortcutGroup::Drawing),
    ("space_", ShortcutGroup::Drawing),
];

/// Each menu's group, by its English name.
fn menu_group(name: &str) -> ShortcutGroup {
    match name {
        "File" => ShortcutGroup::File,
        "Edit" => ShortcutGroup::Edit,
        "View" => ShortcutGroup::View,
        "Model" => ShortcutGroup::Modeling,
        "Toolpaths" => ShortcutGroup::Toolpaths,
        "Machine" => ShortcutGroup::Machine,
        _ => ShortcutGroup::Windows,
    }
}

/// Every action id the menus run, with the group of the menu it is in.
fn menu_actions(menus: &[Menu]) -> Vec<(String, ShortcutGroup)> {
    fn walk(items: &[MenuItem], group: ShortcutGroup, out: &mut Vec<(String, ShortcutGroup)>) {
        for item in items {
            walk(&item.children, group, out);
            if !item.action.is_empty() {
                out.push((item.action.clone(), group));
            }
        }
    }
    let mut out = vec![];
    for menu in menus {
        walk(&menu.items, menu_group(&menu.name), &mut out);
    }
    out
}

/// Every tool on a Ribbon tab, with the group its tab (or its Ribbon group) gives it.
fn tab_actions(toolbar: &Toolbar) -> Vec<(&'static str, ShortcutGroup)> {
    let tabs: [(&[ToolGroup], ShortcutGroup); 3] = [
        (&toolbar.groups, ShortcutGroup::Drawing),
        (&toolbar.modeling_groups, ShortcutGroup::Modeling),
        (&toolbar.toolpath_groups, ShortcutGroup::Toolpaths),
    ];
    let mut out = vec![];
    for (groups, tab) in tabs {
        for g in groups {
            let group = TAB_GROUPS_ELSEWHERE
                .iter()
                .find(|(name, _)| *name == g.name)
                .map_or(tab, |(_, group)| *group);
            out.extend(g.tools.iter().map(|&id| (id, group)));
        }
    }
    out
}

/// Which group each action is in: [`EDITING`] in Edit and select, then by its Ribbon tab, then
/// by its menu, then by [`BY_NAME`], else Windows, settings and help.
pub(crate) struct Grouping {
    tabs: Vec<(&'static str, ShortcutGroup)>,
    menus: Vec<(String, ShortcutGroup)>,
}

impl Grouping {
    pub(crate) fn new() -> Self {
        Self {
            tabs: tab_actions(&Toolbar::new()),
            menus: menu_actions(&MenuSystem::new().menus),
        }
    }

    /// `id`'s group; `None` for an action on no tab and in no menu that [`BY_NAME`] misses.
    pub(crate) fn placed(&self, id: &str) -> Option<ShortcutGroup> {
        if id == crate::shortcut::PAN_DRAG {
            return Some(ShortcutGroup::View);
        }
        // a tool form's Close: with the windows
        if id == crate::shortcut::CLOSE_KEEP {
            return Some(ShortcutGroup::Windows);
        }
        if EDITING.contains(&id) {
            return Some(ShortcutGroup::Edit);
        }
        (self.tabs.iter().find(|(a, _)| *a == id).map(|(_, g)| *g))
            .or_else(|| self.menus.iter().find(|(a, _)| a == id).map(|(_, g)| *g))
            .or_else(|| (BY_NAME.iter().find(|(word, _)| id.contains(word))).map(|(_, g)| *g))
    }

    /// `id`'s group: an action on no tab and in no menu goes in Windows, settings and help.
    pub(crate) fn of(&self, id: &str) -> ShortcutGroup {
        self.placed(id).unwrap_or(ShortcutGroup::Windows)
    }
}

//! Modules (add-ons of kind `module`, installed like any add-on): their tools join the registry, their buttons join
//! their groups in every layout, and their tooltips and pictures are found the way the
//! built-in tools' are, so nothing on screen tells a module's tool from PowerWhittle's own
//! ([`powerwhittle_modules`]).
//!
//! What every tool's name, tooltip and picture is looked up by is the tool's id; the
//! tooltips and pictures modules bring are kept here once they are read at start-up
//! ([`about`], [`icon_files`]).

use crate::gui::{ToolGroup, Toolbar};
use powerwhittle_core::Registry;
use powerwhittle_modules::{Module, PageKind, Placement};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, RwLock};

/// What the installed modules brought, kept for the look-ups by id.
#[derive(Default)]
struct Brought {
    /// Each module tool's tooltip, by its command id.
    abouts: HashMap<&'static str, &'static str>,
    /// Each module tool's picture: its icon key and file.
    icons: Vec<(String, PathBuf)>,
}

static BROUGHT: LazyLock<RwLock<Brought>> = LazyLock::new(RwLock::default);

/// What module tool `id` does, as its `module.toml` says it; `None` for any other tool.
pub fn about(id: &str) -> Option<&'static str> {
    BROUGHT.read().ok()?.abouts.get(id).copied()
}

/// The pictures of the modules' tools, by icon key, for the icon set to index.
pub fn icon_files() -> Vec<(String, PathBuf)> {
    BROUGHT
        .read()
        .map_or_else(|_| Vec::new(), |b| b.icons.clone())
}

/// An installed module found in the add-ons folder: its folder, id, name and program, and
/// whether it was signed with PowerWhittle's release key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub folder: PathBuf,
    pub id: String,
    pub name: String,
    pub program: Option<String>,
    pub signed: bool,
}

/// The modules installed in `addons`, by id.
pub fn from_addons(addons: &Path) -> Vec<Found> {
    use powerwhittle_updater::addon::{MANIFEST, Manifest, installed};
    let mut found: Vec<Found> = std::fs::read_dir(addons)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().into_string().ok()?;
            let record = installed(addons, &id)?;
            let text = std::fs::read_to_string(entry.path().join(MANIFEST)).ok()?;
            let manifest = Manifest::parse(&text).ok()?;
            (manifest.kind == MODULE).then(|| Found {
                folder: entry.path(),
                id,
                name: manifest.name,
                program: manifest.program,
                signed: record.signed,
            })
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// The add-on kind a module is (`kind = "module"` in its `addon.toml`).
pub const MODULE: &str = "module";

/// What [`load`] made of the installed modules.
#[derive(Default)]
pub struct Loaded {
    pub modules: Vec<Module>,
    /// Modules or tools that could not be used, each with why, worded for the user.
    pub problems: Vec<String>,
}

/// Reads the modules `found`, adds their tools to `registry` and their buttons to `toolbar`,
/// and keeps their tooltips and pictures for the look-ups by id. A module not signed with
/// PowerWhittle's release key is not loaded yet: its program would run unasked.
pub fn load(registry: &mut Registry, toolbar: &mut Toolbar, found: &[Found]) -> Loaded {
    let mut loaded = Loaded::default();
    let mut brought = Brought::default();
    for module in found {
        if !module.signed {
            loaded.problems.push(format!(
                "The {} module is not signed with PowerWhittle's key, so its tools are not \
                 offered",
                module.name
            ));
            continue;
        }
        let read = powerwhittle_modules::read(
            &module.id,
            &module.name,
            &module.folder,
            module.program.as_deref(),
        );
        let (read, tools, placements) = match read {
            Ok(read) => read,
            Err(why) => {
                loaded.problems.push(why);
                continue;
            }
        };
        for (tool, placement) in tools.into_iter().zip(placements) {
            let id = placement.command;
            if registry.get(id).is_some() {
                loaded.problems.push(format!(
                    "The {} module's tool {id} is there twice",
                    module.name
                ));
                continue;
            }
            if let Some(def) = read
                .file
                .tools
                .iter()
                .find(|d| powerwhittle_modules::command_id(&module.id, &d.id) == id)
            {
                let about: &'static str = Box::leak(def.tooltip.clone().into_boxed_str());
                brought.abouts.insert(id, about);
            }
            if let Some(icon) = placement.icon.clone() {
                brought.icons.push(icon);
            }
            if let Err(why) = place(toolbar, &placement) {
                loaded
                    .problems
                    .push(format!("The {} module: {why}", module.name));
            }
            registry.add_dyn(Box::new(tool));
        }
        loaded.modules.push(read);
    }
    // added to what is kept, never in place of it: the app reads its modules once
    if let Ok(mut kept) = BROUGHT.write() {
        kept.abouts.extend(brought.abouts);
        kept.icons.extend(brought.icons);
    }
    loaded
}

/// Puts a module tool's button in its group, after the tool it names (else last); in the
/// page's first group when no group has that name, saying so.
fn place(toolbar: &mut Toolbar, placement: &Placement) -> Result<(), String> {
    let (main, more) = match placement.page {
        PageKind::Design => (&mut toolbar.groups, Some(&mut toolbar.modeling_groups)),
        PageKind::Toolpaths => (&mut toolbar.toolpath_groups, None),
    };
    let named = |g: &&mut ToolGroup| g.name == placement.group;
    if let Some(group) = main.iter_mut().find(named) {
        insert(group, placement);
        return Ok(());
    }
    if let Some(group) = more.and_then(|more| more.iter_mut().find(named)) {
        insert(group, placement);
        return Ok(());
    }
    let Some(group) = main.first_mut() else {
        return Ok(());
    };
    insert(group, placement);
    Err(format!(
        "there is no tool group called \"{}\", so {} is in {}",
        placement.group, placement.command, group.name
    ))
}

fn insert(group: &mut ToolGroup, placement: &Placement) {
    let mut tools: Vec<&'static str> = group.tools.to_vec();
    let at = placement
        .after
        .as_deref()
        .and_then(|after| tools.iter().position(|t| *t == after))
        .map_or(tools.len(), |i| i + 1);
    tools.insert(at, placement.command);
    // read once at start-up, kept as long as the app runs, as the built-in groups are
    group.tools = Box::leak(tools.into_boxed_slice());
}

#[cfg(test)]
mod tests;

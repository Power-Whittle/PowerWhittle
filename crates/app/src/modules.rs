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
use powerwhittle_modules::manifest::SettingDef;
use powerwhittle_modules::{Module, PageKind, Placement, Settings};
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
    /// Each module's own settings: what Options ▸ Add-ons shows, and where its tools read them.
    settings: Vec<(Asked, Settings)>,
    /// Each module's folder, by id, for the pictures it brings for icon themes.
    folders: Vec<(String, PathBuf)>,
    /// The Did You Know? tips the modules bring.
    tips: Vec<Tip>,
}

/// A Did You Know? tip a module brings, ready to join PowerWhittle's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tip {
    /// What it says, in English Markdown.
    pub text: &'static str,
    /// Its picture: the key of one drawn for it, or its tool's command id.
    pub picture: TipPicture,
    /// The help page its Tell me more opens.
    pub topic: &'static str,
    /// Whether it is about a Process tool, so listed with the toolpath tips.
    pub toolpaths: bool,
}

/// What a module's tip shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipPicture {
    /// A picture drawn for the tip, by its icon key.
    Scene(&'static str),
    /// The tool's button icon, by the tool's command id.
    Tool(&'static str),
}

/// A module's own settings, as Options ▸ Add-ons lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub id: String,
    pub name: String,
    /// What its `module.toml` asks for; none for a module without settings.
    pub settings: Vec<SettingDef>,
    /// It draws with Google AI, using the shared key (Options ▸ Google AI).
    pub uses_google_ai: bool,
}

static BROUGHT: LazyLock<RwLock<Brought>> = LazyLock::new(RwLock::default);

/// What module tool `id` does, as its `module.toml` says it; `None` for any other tool.
pub fn about(id: &str) -> Option<&'static str> {
    BROUGHT.read().ok()?.abouts.get(id).copied()
}

/// The pictures the modules bring (their tools' icons, form pictures and tip pictures), by
/// icon key, for the icon set to index.
pub fn icon_files() -> Vec<(String, PathBuf)> {
    BROUGHT
        .read()
        .map_or_else(|_| Vec::new(), |b| b.icons.clone())
}

/// Where a module keeps its pictures for an icon theme's set: `themes/<set>/`, laid out as
/// its own folder (`themes/3d/frame.png` is the 3D set's `frame.png`).
const THEMES: &str = "themes";

/// The pictures the modules bring for the icon set `set` (as Options keeps it,
/// `<add-on id>/<set folder>`), by the icon key each draws over.
pub fn themed_files(set: &str) -> Vec<(String, PathBuf)> {
    let Some(folder) = set.rsplit('/').next().filter(|f| !f.is_empty()) else {
        return Vec::new();
    };
    let Ok(brought) = BROUGHT.read() else {
        return Vec::new();
    };
    brought
        .folders
        .iter()
        .flat_map(|(id, dir)| pictures_under(&dir.join(THEMES).join(folder), id, &[]))
        .collect()
}

/// The modules' Did You Know? tips.
pub fn tips() -> Vec<Tip> {
    BROUGHT
        .read()
        .map_or_else(|_| Vec::new(), |b| b.tips.clone())
}

/// The modules loaded, each with the settings it asks for, by name.
pub fn with_settings() -> Vec<Asked> {
    let mut asked: Vec<Asked> = BROUGHT.read().map_or_else(
        |_| Vec::new(),
        |b| b.settings.iter().map(|(a, _)| a.clone()).collect(),
    );
    asked.sort_by(|a, b| a.name.cmp(&b.name));
    asked
}

/// Hands each loaded module the settings set for it in Options ▸ Add-ons, for its tools'
/// next run. Called whenever the options are read or applied.
pub fn use_settings(chosen: &crate::options::ModuleSettings) {
    let Ok(brought) = BROUGHT.read() else {
        return;
    };
    for (asked, settings) in &brought.settings {
        if let Ok(mut settings) = settings.write() {
            *settings = chosen.of(&asked.id);
        }
    }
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
            let (tool, taken) = keep_shortcut_if_free(registry, tool);
            if let Some(why) = taken {
                loaded
                    .problems
                    .push(format!("The {} module: {why}", module.name));
            }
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
            if let Err(why) = place(toolbar, &placement) {
                loaded
                    .problems
                    .push(format!("The {} module: {why}", module.name));
            }
            registry.add_dyn(Box::new(tool));
        }
        loaded.problems.extend(bring_words_and_help(&read));
        let asked = Asked {
            id: read.id.clone(),
            name: read.name.clone(),
            settings: read.file.settings.clone(),
            uses_google_ai: read
                .file
                .uses
                .contains(&powerwhittle_modules::manifest::Uses::GoogleAiKey),
        };
        brought.settings.push((asked, read.settings.clone()));
        // every picture in its folder, its help's and its themes' apart (they are found there)
        brought
            .icons
            .extend(pictures_under(&read.folder, &read.id, &[HELP, THEMES]));
        brought.folders.push((read.id.clone(), read.folder.clone()));
        brought.tips.extend(tips_of(&read));
        loaded.modules.push(read);
    }
    // added to what is kept, never in place of it: the app reads its modules once
    if let Ok(mut kept) = BROUGHT.write() {
        kept.abouts.extend(brought.abouts);
        kept.icons.extend(brought.icons);
        kept.settings.extend(brought.settings);
        kept.folders.extend(brought.folders);
        kept.tips.extend(brought.tips);
    }
    loaded
}

/// `tool` with the shortcut it suggests, unless that is not a shortcut or another action
/// already has it; then without, and why, worded for the user.
fn keep_shortcut_if_free(
    registry: &Registry,
    tool: powerwhittle_modules::ModuleTool,
) -> (powerwhittle_modules::ModuleTool, Option<String>) {
    use powerwhittle_core::DynCommand as _;
    let wanted = tool.meta().shortcut;
    if wanted.is_empty() {
        return (tool, None);
    }
    let Some(keys) = crate::shortcut::parse(wanted) else {
        let why = format!("{} has no shortcut: \"{wanted}\" is not a key", tool.id());
        return (tool.without_shortcut(), Some(why));
    };
    let commands = registry.iter().map(|c| (c.id(), c.meta().shortcut));
    let built_ins = crate::app::built_ins::BUILT_INS
        .iter()
        .map(|b| (b.id, b.keys));
    let holder = commands
        .chain(built_ins)
        .find(|(_, other)| crate::shortcut::parse(other) == Some(keys))
        .map(|(id, _)| id);
    match holder {
        Some(holder) => {
            let why = format!(
                "{} has no shortcut: {wanted} is {holder}'s. Give it one in Edit ▸ Options ▸ \
                 Mouse and Shortcuts",
                tool.id()
            );
            (tool.without_shortcut(), Some(why))
        }
        None => (tool, None),
    }
}

/// Module `module`'s tips, its words and pictures made to last as long as the app.
fn tips_of(module: &Module) -> Vec<Tip> {
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    module
        .file
        .tips
        .iter()
        .map(|tip| {
            let tool = tip
                .tool
                .as_ref()
                .and_then(|t| module.file.tools.iter().find(|d| &d.id == t));
            let command = tool.map(|t| leak(powerwhittle_modules::command_id(&module.id, &t.id)));
            let picture = match (&tip.picture, command) {
                (Some(file), _) => TipPicture::Scene(leak(format!("modules/{}/{file}", module.id))),
                (None, Some(command)) => TipPicture::Tool(command),
                (None, None) => TipPicture::Scene(""),
            };
            Tip {
                text: leak(tip.text.clone()),
                picture,
                // a tip about no tool says more where modules are explained
                topic: command.unwrap_or("addons"),
                toolpaths: tool.is_some_and(|t| t.page == PageKind::Toolpaths),
            }
        })
        .collect()
}

/// Every picture (`.svg`, `.png`, `.bmp`) under `dir`, but not in the folders named `skip`,
/// keyed `modules/<id>/<its place under dir>`.
fn pictures_under(dir: &Path, id: &str, skip: &[&str]) -> Vec<(String, PathBuf)> {
    every_file_under(dir)
        .into_iter()
        .filter(|f| {
            f.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| matches!(e, "svg" | "png" | "bmp"))
        })
        .filter_map(|file| {
            let rel: Vec<String> = file
                .strip_prefix(dir)
                .ok()?
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            if rel.len() > 1 && skip.contains(&rel[0].as_str()) {
                return None;
            }
            Some((format!("modules/{id}/{}", rel.join("/")), file))
        })
        .collect()
}

/// Where a module keeps its words: `words/<language>.ftl` (`words/en.ftl`, `words/ru.ftl`).
const WORDS: &str = "words";
/// Where a module keeps its help: `help/<tool id>.md`, and pictures under `help/pictures/`.
const HELP: &str = "help";

/// Adds `module`'s words and help pages to PowerWhittle's own: its words fill in keys
/// PowerWhittle has none for (`tools-module-…` names its tools, `tooltip-module-…` says what
/// they do), each tool's page becomes the tool's help page, and the pictures the pages show
/// are found under `pictures/modules/<module id>/`. Returns what was wrong, in the user's
/// words.
fn bring_words_and_help(module: &Module) -> Vec<String> {
    let mut problems = Vec::new();
    let name = &module.name;
    for file in files_in(&module.folder.join(WORDS), "ftl") {
        let Some(language) = file.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        match std::fs::read_to_string(&file) {
            Ok(text) => {
                let named = format!("{}/{WORDS}/{language}.ftl", module.id);
                for why in powerwhittle_i18n::add_words(language, &[(named.as_str(), &text)]) {
                    problems.push(format!("The {name} module's words: {why}"));
                }
            }
            Err(e) => problems.push(format!("The {name} module's words would not read ({e})")),
        }
    }
    let help = module.folder.join(HELP);
    for tool in &module.file.tools {
        let Ok(text) = std::fs::read_to_string(help.join(format!("{}.md", tool.id))) else {
            continue;
        };
        // its pictures are kept apart from PowerWhittle's own and other modules'
        let text = text.replace("](pictures/", &format!("](pictures/modules/{}/", module.id));
        let id = powerwhittle_modules::command_id(&module.id, &tool.id);
        if let Err(why) = powerwhittle_help::add_page(&id, &text) {
            problems.push(format!("The {name} module's help for {}: {why}", tool.name));
        }
    }
    let pictures = help.join("pictures");
    for file in every_file_under(&pictures) {
        let (Ok(rel), Ok(bytes)) = (file.strip_prefix(&pictures), std::fs::read(&file)) else {
            continue;
        };
        let rel: Vec<String> = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        powerwhittle_help::add_picture(&format!("modules/{}/{}", module.id, rel.join("/")), bytes);
    }
    problems
}

/// The files in `dir` ending `.ext`, by name.
fn files_in(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).map_or_default(|entries| {
        entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == ext))
            .collect()
    });
    files.sort();
    files
}

/// Every file under `dir`, in its folders too.
fn every_file_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out.sort();
    out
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

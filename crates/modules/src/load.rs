//! Reads an installed module's folder into the tools it brings.

use crate::manifest::{FILE, ModuleFile, PageKind, Uses};
use crate::tool::{ModuleTool, Runner, Settings, icon_key};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// An installed module, read.
pub struct Module {
    /// Its id (its folder's name).
    pub id: String,
    /// Its name, as the user knows it.
    pub name: String,
    pub folder: PathBuf,
    pub file: ModuleFile,
    /// Its own settings, shared with its tools.
    pub settings: Settings,
}

/// Where a module's tool goes among the tools, for the app to place its button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    /// Its command's id.
    pub command: &'static str,
    pub page: PageKind,
    /// The tool group it joins, by English name.
    pub group: String,
    /// The tool it sits after in that group.
    pub after: Option<String>,
    /// Its picture: the key its command names it by, and the file.
    pub icon: Option<(String, PathBuf)>,
}

/// Reads the module `id` (named `name`) installed in `folder`, whose `addon.toml` names
/// `program` (without `.exe`, added here on Windows), or whose `module.toml` names a Lua
/// `script` that does the work instead: the module, its tools ready to join the
/// registry, and where each goes. Any mistake in it is said in the user's words.
pub fn read(
    id: &str,
    name: &str,
    folder: &Path,
    program: Option<&str>,
) -> Result<(Module, Vec<ModuleTool>, Vec<Placement>), String> {
    let text = std::fs::read_to_string(folder.join(FILE))
        .map_err(|e| format!("The {name} module has no {FILE} ({e}). Install it again"))?;
    let file = ModuleFile::parse(&text).map_err(|why| format!("The {name} module: {why}"))?;
    let settings = Settings::default();
    // a script, when it has one, else its program
    let runner = match (&file.script, program) {
        (Some(script), _) => Some(Runner::Script(folder.join(script))),
        (None, Some(p)) => Some(Runner::Program(
            folder.join(format!("{p}{}", std::env::consts::EXE_SUFFIX)),
        )),
        (None, None) => None,
    };
    let mut tools = Vec::new();
    let mut placements = Vec::new();
    for def in &file.tools {
        let Some(runner) = &runner else {
            return Err(format!(
                "The {name} module has tools but no program or script to run them. Install it \
                 again"
            ));
        };
        let schema = match &def.settings {
            Some(file) => read_schema(&folder.join(file))
                .map(|schema| with_pictures_of(schema, id))
                .map_err(|why| format!("The {name} module's tool {}: {why}", def.name))?,
            None => serde_json::json!({ "type": "object", "properties": {} }),
        };
        let mut tool = ModuleTool::new(
            id,
            name,
            def,
            schema,
            runner.clone(),
            folder.to_path_buf(),
            settings.clone(),
        );
        if file.uses.contains(&Uses::GoogleAiKey) {
            tool = tool.with_ai(crate::ai::shared());
        }
        placements.push(Placement {
            command: powerwhittle_core::DynCommand::id(&tool),
            page: def.page,
            group: def.group.clone(),
            after: def.after.clone(),
            icon: def
                .icon
                .as_ref()
                .map(|file| (icon_key(id, file), folder.join(file))),
        });
        tools.push(tool);
    }
    let module = Module {
        id: id.to_owned(),
        name: name.to_owned(),
        folder: folder.to_path_buf(),
        file,
        settings,
    };
    Ok((module, tools, placements))
}

/// The keys a form names its pictures by (a measurements picture, a choice's pictures).
const PICTURE_KEYS: [&str; 2] = ["x-diagram", "x-icon"];

/// `schema` with the pictures it names (files in module `id`'s folder) named the way the
/// app finds them, `modules/<id>/<file>`, so they are told apart from PowerWhittle's own.
fn with_pictures_of(mut schema: Value, id: &str) -> Value {
    fn walk(value: &mut Value, id: &str) {
        match value {
            Value::Object(map) => {
                for (key, inner) in map.iter_mut() {
                    if PICTURE_KEYS.contains(&key.as_str())
                        && let Value::String(file) = inner
                    {
                        *file = icon_key(id, file);
                    } else {
                        walk(inner, id);
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|v| walk(v, id)),
            _ => {}
        }
    }
    walk(&mut schema, id);
    schema
}

/// A tool's form settings, as a JSON schema.
fn read_schema(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("its settings file {} would not read ({e})", path.display()))?;
    let schema: Value = serde_json::from_str(&text)
        .map_err(|e| format!("its settings file is not a JSON schema ({e})"))?;
    if schema.get("type").and_then(Value::as_str) != Some("object") {
        return Err("its settings file must describe an object (\"type\": \"object\")".into());
    }
    Ok(schema)
}

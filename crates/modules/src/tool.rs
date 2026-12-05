//! A module's tool as a command, like any built-in one: named, filed in its group, with a
//! settings form, run by the module's program ([`crate::protocol`]).

use crate::ai::AiShare;
use crate::manifest::{FormKind, ToolDef};
use crate::protocol::{self, Material, Request};
use powerwhittle_core::document::{Document, Units};
use powerwhittle_core::{Change, CommandError, Drag, DynCommand, Form, Meta};
use serde_json::{Map, Value};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::Duration;

/// The id every module tool's command has: `module_`, the module's id and the tool's, with
/// `-` made `_` (the module `ai-ornament`'s tool `fill` is `module_ai_ornament_fill`).
pub fn command_id(module: &str, tool: &str) -> String {
    format!("module_{}_{tool}", module.replace('-', "_"))
}

/// The icon key a module tool's picture is known by: `modules/`, the module's id and the
/// file's path in the module's folder.
pub fn icon_key(module: &str, file: &str) -> String {
    format!("modules/{module}/{file}")
}

/// A module's own settings (Settings ▸ Modules), shared by its tools so a change is seen by
/// the next run.
pub type Settings = Arc<RwLock<Map<String, Value>>>;

/// One module tool, ready to join the [`powerwhittle_core::Registry`] with `add_dyn`.
/// What does a module's work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runner {
    /// Its own program (`program` in its `addon.toml`), run on its own.
    Program(PathBuf),
    /// A plain Lua script (`script` in its `module.toml`), run in PowerWhittle's sandbox.
    Script(PathBuf),
}

pub struct ModuleTool {
    id: &'static str,
    meta: Meta,
    /// Its id within the module, which its program knows it by.
    tool: String,
    schema: Value,
    defaults: Value,
    /// The module's name, as the user knows it, for messages.
    module: String,
    runner: Runner,
    folder: PathBuf,
    settings: Settings,
    limit: Duration,
    /// The shared Google AI key and allowance, for a module that `uses` them.
    ai: Option<AiShare>,
}

impl ModuleTool {
    /// The tool `def` of module `module_id` (named `module_name`), run in
    /// `folder` by `runner`; `schema` is its form's settings (an empty one for none).
    pub fn new(
        module_id: &str,
        module_name: &str,
        def: &ToolDef,
        schema: Value,
        runner: Runner,
        folder: PathBuf,
        settings: Settings,
    ) -> Self {
        // a module is read once, when the app starts, and lives as long as the app
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let icon = def
            .icon
            .as_ref()
            .map_or("", |file| leak(icon_key(module_id, file)));
        let meta = Meta {
            label: leak(def.name.clone()),
            group: leak(def.group.clone()),
            icon,
            shortcut: def.shortcut.clone().map_or("", leak),
            form: match def.form {
                FormKind::Create => Form::Create,
                FormKind::Apply => Form::Apply,
            },
        };
        let defaults = defaults_of(&schema);
        Self {
            id: leak(command_id(module_id, &def.id)),
            meta,
            tool: def.id.clone(),
            schema,
            defaults,
            module: module_name.to_owned(),
            runner,
            folder,
            settings,
            limit: protocol::TIME_LIMIT,
            ai: None,
        }
    }

    /// The same tool, handed the Google AI key and allowance in `ai` on every run.
    #[must_use]
    pub fn with_ai(mut self, ai: AiShare) -> Self {
        self.ai = Some(ai);
        self
    }

    /// The same tool without the shortcut it suggested, when another action has it.
    #[must_use]
    pub fn without_shortcut(mut self) -> Self {
        self.meta.shortcut = "";
        self
    }

    /// The same tool, stopped after `limit` rather than [`protocol::TIME_LIMIT`].
    #[must_use]
    pub fn with_time_limit(mut self, limit: Duration) -> Self {
        self.limit = limit;
        self
    }

    fn request(&self, doc: &Document, params: &Value) -> Request {
        let selection = doc
            .selection
            .iter()
            .filter(|id| !doc.is_construction(**id))
            .filter_map(|id| doc.vectors.get(id).cloned())
            .collect();
        Request {
            protocol: crate::manifest::PROTOCOL,
            tool: self.tool.clone(),
            params: params.clone(),
            settings: self
                .settings
                .read()
                .map_or_else(|_| Map::new(), |s| s.clone()),
            material: Material {
                width: doc.job.width,
                height: doc.job.height,
                thickness: doc.job.thickness,
            },
            units: match doc.job.units {
                Units::Mm => "mm",
                Units::Inch => "inch",
            }
            .to_owned(),
            selection,
        }
    }
}

impl ModuleTool {
    /// The key and today's allowance put in `settings` for the program, or why the tool
    /// can't run yet, before anything is sent anywhere.
    fn hand_ai(&self, ai: &AiShare, settings: &mut Map<String, Value>) -> Result<(), CommandError> {
        let state = ai
            .read()
            .map_or_else(|_| crate::ai::AiState::default(), |s| s.clone());
        let Some(key) = state.key else {
            return Err(CommandError::Failed(format!(
                "The {} module draws with Google AI, so it needs your Google AI key. Add it in \
                 Edit ▸ Options ▸ Google AI, then try again",
                self.module
            )));
        };
        if state.pictures_left == Some(0) {
            return Err(CommandError::Failed(
                "Today's limit of Google AI pictures is used up. Raise it in Edit ▸ Options ▸ \
                 Google AI, or try again tomorrow"
                    .into(),
            ));
        }
        settings.insert(crate::ai::KEY.into(), Value::String(key));
        settings.insert(
            crate::ai::PICTURES_LEFT.into(),
            state.pictures_left.map_or(Value::Null, Value::from),
        );
        Ok(())
    }
}

/// What a form starts with: each setting's `default` from the schema.
fn defaults_of(schema: &Value) -> Value {
    let defaults: Map<String, Value> = schema
        .get("properties")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(key, property)| Some((key.clone(), property.get("default")?.clone())))
        .collect();
    Value::Object(defaults)
}

impl DynCommand for ModuleTool {
    fn id(&self) -> &'static str {
        self.id
    }

    fn meta(&self) -> Meta {
        self.meta
    }

    fn schema(&self) -> Value {
        self.schema.clone()
    }

    fn default_params(&self) -> Value {
        self.defaults.clone()
    }

    fn initial_params(&self, _doc: &Document) -> Value {
        self.defaults.clone()
    }

    fn params_from(&self, _path: &powerwhittle_core::geometry::Path, _: &Value) -> Option<Value> {
        None
    }

    fn run_json(&self, doc: &Document, params: &Value) -> Result<Change, CommandError> {
        let picked: Vec<_> = doc
            .selection
            .iter()
            .copied()
            .filter(|id| !doc.is_construction(*id) && doc.vectors.contains_key(id))
            .collect();
        if self.meta.form == Form::Apply && picked.is_empty() {
            return Err(CommandError::NothingSelected);
        }
        let mut request = self.request(doc, params);
        if let Some(ai) = &self.ai {
            self.hand_ai(ai, &mut request.settings)?;
        }
        let reply = match &self.runner {
            Runner::Program(program) => {
                protocol::run(&self.module, program, &self.folder, &request, self.limit)
            }
            Runner::Script(script) => protocol::run_script(&self.module, script, &request),
        }
        .map_err(CommandError::Failed)?;
        // what it asked Google for is counted even when it then made nothing
        if let Some(ai) = &self.ai
            && reply.ai_pictures_made > 0
            && let Ok(mut state) = ai.write()
        {
            state.made(reply.ai_pictures_made);
        }
        if let Some(why) = reply.error {
            return Err(CommandError::Failed(why));
        }
        if reply.vectors.is_empty() {
            return Err(CommandError::Failed(format!(
                "The {} module made nothing. Check its settings and what is selected, and try \
                 again",
                self.module
            )));
        }
        let mut change = Change::builder(doc);
        if self.meta.form == Form::Apply {
            for id in picked {
                change.remove(id);
            }
        }
        let made: Vec<_> = reply.vectors.into_iter().map(|p| change.add(p)).collect();
        change.select(made);
        Ok(change.finish())
    }

    fn interactive(&self) -> bool {
        false
    }

    fn drag_params(&self, _drag: Drag, _current: &Value) -> Result<Value, CommandError> {
        Err(CommandError::Failed(format!(
            "{} cannot be drawn with the mouse",
            self.meta.label
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ids_and_icon_keys_are_made_from_the_module_and_the_tool() {
        assert_eq!(command_id("ai-ornament", "fill"), "module_ai_ornament_fill");
        assert_eq!(
            icon_key("ai-ornament", "icons/fill.png"),
            "modules/ai-ornament/icons/fill.png"
        );
    }

    #[test]
    fn a_form_starts_from_the_schemas_defaults() {
        let schema = json!({
            "type": "object",
            "properties": {
                "gap": { "type": "number", "default": 5.0 },
                "style": { "type": "string" }
            }
        });
        assert_eq!(defaults_of(&schema), json!({ "gap": 5.0 }));
        assert_eq!(defaults_of(&json!({})), json!({}));
    }
}

//! Edit ▸ Options ▸ Add-ons: each installed module's own settings, such as the key a module
//! needs for a web service. The page lists them itself, by module, from what each module's
//! `module.toml` asks for ([`crate::modules::with_settings`]).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The Modules page's key.
pub const MODULES: &str = "modules";

/// Each module's settings, by module id, then by setting key. Keys and passwords are kept
/// apart from the rest so a backup can leave them out unless asked.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ModuleSettings {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(skip)]
    pub values: BTreeMap<String, BTreeMap<String, String>>,
    /// The settings a module marks `secret`: never shown in full, never in job files, backups
    /// (unless asked) or bug reports.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(skip)]
    pub secrets: BTreeMap<String, BTreeMap<String, String>>,
}

impl ModuleSettings {
    /// What setting `key` of module `module` is set to; empty when it is not set.
    #[must_use]
    pub fn get(&self, module: &str, key: &str, secret: bool) -> &str {
        self.kind(secret)
            .get(module)
            .and_then(|m| m.get(key))
            .map_or("", String::as_str)
    }

    /// Sets setting `key` of module `module`; an empty value is taken out.
    pub fn set(&mut self, module: &str, key: &str, secret: bool, value: &str) {
        let kind = if secret {
            &mut self.secrets
        } else {
            &mut self.values
        };
        let settings = kind.entry(module.to_owned()).or_default();
        if value.is_empty() {
            settings.remove(key);
        } else {
            settings.insert(key.to_owned(), value.to_owned());
        }
        if settings.is_empty() {
            kind.remove(module);
        }
    }

    /// Module `module`'s settings, its secrets with them, as its program is handed them.
    #[must_use]
    pub fn of(&self, module: &str) -> serde_json::Map<String, serde_json::Value> {
        [&self.values, &self.secrets]
            .into_iter()
            .filter_map(|kind| kind.get(module))
            .flatten()
            .map(|(key, value)| (key.clone(), value.clone().into()))
            .collect()
    }

    fn kind(&self, secret: bool) -> &BTreeMap<String, BTreeMap<String, String>> {
        if secret { &self.secrets } else { &self.values }
    }
}

/// Secrets shown by name only, so a log or a panic message never holds one.
impl std::fmt::Debug for ModuleSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let hidden: BTreeMap<&String, Vec<&String>> = self
            .secrets
            .iter()
            .map(|(module, keys)| (module, keys.keys().collect()))
            .collect();
        f.debug_struct("ModuleSettings")
            .field("values", &self.values)
            .field("secrets (hidden)", &hidden)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_modules_settings_reach_it_together_and_its_secrets_stay_hidden() {
        let mut settings = ModuleSettings::default();
        settings.set("ornament", "style", false, "lace");
        settings.set("ornament", "gemini_api_key", true, "abc123");
        assert_eq!(settings.get("ornament", "gemini_api_key", true), "abc123");
        assert_eq!(settings.get("ornament", "gemini_api_key", false), "");
        let handed = settings.of("ornament");
        assert_eq!(handed["style"], "lace");
        assert_eq!(handed["gemini_api_key"], "abc123");
        assert!(settings.of("frames").is_empty());
        assert!(!format!("{settings:?}").contains("abc123"));

        // emptied, a setting is gone, and so is a module with none left
        settings.set("ornament", "gemini_api_key", true, "");
        assert!(settings.secrets.is_empty());
        let json = serde_json::to_value(&settings).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "values": { "ornament": { "style": "lace" } } })
        );
    }
}

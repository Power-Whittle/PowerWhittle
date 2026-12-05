//! `module.toml`: what a module brings, read the same way for every module. It sits beside
//! the module's `addon.toml` (its id, name, version and program, as for any add-on).
//!
//! ```toml
//! protocol = 1
//! script = "ornament.lua"   # optional: its tools run as this plain Lua script, not a program
//! uses = ["google_ai_key"]  # optional: what of PowerWhittle's own it needs handed to it
//!
//! [[tool]]
//! id = "ornament"
//! name = "Fill with Ornament"
//! tooltip = "Fills the selected shapes with an ornament drawn in the style you pick"
//! page = "design"          # or "toolpaths"
//! group = "Create Vectors" # the tool group its button joins, by its English name
//! after = "draw_star"      # optional: the tool it sits after; else last in the group
//! icon = "ornament.png"    # optional: a picture in the module's folder
//! form = "create"          # "create" (makes something new) or "apply" (changes the selection)
//! settings = "ornament.schema.json" # optional: its form's settings, as a JSON schema
//! shortcut = "Ctrl+Shift+O" # optional: the key it suggests, kept only if nothing has it
//!
//! [[tip]]                   # optional: Did You Know? tips about its tools
//! text = "**Fill with Ornament** draws a border to fit any shape you select."
//! tool = "ornament"         # optional: the tip shows its icon, and Tell me more its help
//! picture = "tips/fill.svg" # optional: a picture drawn for the tip instead
//!
//! [[setting]]               # the module's own settings, in Settings > Modules > its name
//! key = "style"
//! name = "Drawing style"
//! secret = false            # true for a password: never shown in full, never in job files
//! ```
//!
//! `uses = ["google_ai_key"]`: the person's Google AI key, set once in Options ▸ Google AI
//! for every tool that draws with Google, is handed to its program as the setting
//! `google_ai_key`, with how many pictures it may still make today as `ai_pictures_left`
//! ([`crate::ai`]). A module never asks for that key as a setting of its own.

use serde::Deserialize;

/// The file every module has beside its `addon.toml`.
pub const FILE: &str = "module.toml";

/// The version of the exchange between PowerWhittle and a module's program
/// ([`crate::protocol`]) this PowerWhittle speaks.
pub const PROTOCOL: u32 = 1;

/// A module's `module.toml`, read.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleFile {
    /// The exchange its program speaks: [`PROTOCOL`] or older.
    pub protocol: u32,
    /// A plain Lua script in its folder that does its tools' work, in PowerWhittle's own
    /// sandbox; without one, the program its `addon.toml` names does.
    #[serde(default)]
    pub script: Option<String>,
    /// What of PowerWhittle's own the module needs handed to it.
    #[serde(default)]
    pub uses: Vec<Uses>,
    #[serde(default, rename = "tool")]
    pub tools: Vec<ToolDef>,
    #[serde(default, rename = "setting")]
    pub settings: Vec<SettingDef>,
    #[serde(default, rename = "tip")]
    pub tips: Vec<TipDef>,
}

/// One tool a module brings.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolDef {
    /// Its id within the module: lower-case letters, digits and `_`.
    pub id: String,
    /// Its name on its button, in Find Tool and on its form, in English.
    pub name: String,
    /// What it does, in a sentence: its tooltip and the status line's words.
    pub tooltip: String,
    /// Which kind of tool it is: Create/Edit or Process.
    pub page: PageKind,
    /// The tool group its button joins, by the group's English name.
    pub group: String,
    /// The tool it sits after in that group; last in the group without one.
    #[serde(default)]
    pub after: Option<String>,
    /// Its button's picture: a file in the module's folder.
    #[serde(default)]
    pub icon: Option<String>,
    pub form: FormKind,
    /// Its form's settings: a JSON schema file in the module's folder, read like a built-in
    /// tool's. Without one the form has no settings.
    #[serde(default)]
    pub settings: Option<String>,
    /// The shortcut it suggests (`Ctrl+Shift+O`): kept only when no other action has it.
    #[serde(default)]
    pub shortcut: Option<String>,
}

/// A Did You Know? tip a module brings.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TipDef {
    /// What it says, in English Markdown; the module's words can translate it.
    pub text: String,
    /// The module's tool it is about (its id in the module): its icon is the tip's picture
    /// and its help page the tip's Tell me more.
    #[serde(default)]
    pub tool: Option<String>,
    /// A picture drawn for the tip, in the module's folder, shown instead of the tool's icon.
    #[serde(default)]
    pub picture: Option<String>,
}

/// Something of PowerWhittle's own a module may ask for by name in `uses`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Uses {
    /// The person's Google AI key (Options ▸ Google AI) and today's picture allowance
    /// ([`crate::ai`]).
    GoogleAiKey,
}

/// Which page a module's tool is with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageKind {
    /// The Create/Edit tools: drawing, editing, arranging, modeling.
    Design,
    /// The Process tools: toolpaths and what the machine runs.
    Toolpaths,
}

/// What pressing a module tool's form button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormKind {
    /// Makes new vectors from its settings (and the selection, when it reads one): **Create**.
    Create,
    /// Changes the selected vectors, which the new ones take the place of: **Apply**.
    Apply,
}

/// One of a module's own settings.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingDef {
    /// What its program is handed it as: lower-case letters, digits and `_`.
    pub key: String,
    /// Its name in Settings, in English.
    pub name: String,
    /// A key or password: shown hidden, and kept out of job files, backups and bug reports.
    #[serde(default)]
    pub secret: bool,
}

impl ModuleFile {
    /// Reads a `module.toml`, or says what is wrong with it, worded for the user.
    pub fn parse(text: &str) -> Result<Self, String> {
        let file: Self =
            toml::from_str(text).map_err(|e| format!("its {FILE} does not read: {e}"))?;
        if file.protocol == 0 || file.protocol > PROTOCOL {
            return Err(format!(
                "it needs a newer PowerWhittle (it speaks module protocol {}, this PowerWhittle \
                 speaks up to {PROTOCOL}). Update PowerWhittle (Help ▸ Check for Updates)",
                file.protocol
            ));
        }
        if let Some(script) = &file.script
            && !plain_file(script)
        {
            return Err(format!("it names an odd script file \"{script}\""));
        }
        for tool in &file.tools {
            check_word("tool id", &tool.id)?;
            for (what, file) in [("icon", &tool.icon), ("settings", &tool.settings)] {
                if let Some(file) = file
                    && !plain_file(file)
                {
                    return Err(format!(
                        "tool \"{}\" names an odd {what} file \"{file}\"",
                        tool.id
                    ));
                }
            }
            if tool.name.trim().is_empty() || tool.tooltip.trim().is_empty() {
                return Err(format!("tool \"{}\" needs a name and a tooltip", tool.id));
            }
        }
        if let Some(twice) = first_repeat(file.tools.iter().map(|t| t.id.as_str())) {
            return Err(format!("two tools are called \"{twice}\""));
        }
        for tip in &file.tips {
            if tip.text.trim().is_empty() {
                return Err("a tip has no text".into());
            }
            if let Some(tool) = &tip.tool
                && !file.tools.iter().any(|t| &t.id == tool)
            {
                return Err(format!(
                    "a tip is about tool \"{tool}\", which it does not have"
                ));
            }
            if let Some(picture) = &tip.picture
                && !plain_file(picture)
            {
                return Err(format!("a tip names an odd picture file \"{picture}\""));
            }
        }
        for setting in &file.settings {
            check_word("setting key", &setting.key)?;
            if crate::ai::HANDED.contains(&setting.key.as_str()) {
                return Err(format!(
                    "its setting \"{}\" is PowerWhittle's own: ask for it with \
                     uses = [\"google_ai_key\"] instead",
                    setting.key
                ));
            }
        }
        if let Some(twice) = first_repeat(file.settings.iter().map(|s| s.key.as_str())) {
            return Err(format!("two settings are called \"{twice}\""));
        }
        Ok(file)
    }
}

/// Fails unless `word` is lower-case letters, digits and `_`, starting with a letter.
fn check_word(what: &str, word: &str) -> Result<(), String> {
    let fine = word.starts_with(|c: char| c.is_ascii_lowercase())
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if fine {
        Ok(())
    } else {
        Err(format!(
            "the {what} \"{word}\" must be lower-case letters, digits and _"
        ))
    }
}

/// A file inside the module's folder, named without leaving it: no `..`, no root, `/` only
/// between folders.
fn plain_file(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.contains(':')
        && name.split('/').all(|part| !part.is_empty() && part != "..")
}

fn first_repeat<'a>(items: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mut seen = std::collections::BTreeSet::new();
    items.into_iter().find(|item| !seen.insert(*item))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_TOOL: &str = r#"
protocol = 1

[[tool]]
id = "ornament"
name = "Fill with Ornament"
tooltip = "Fills the selected shapes with an ornament"
page = "design"
group = "Create Vectors"
after = "draw_star"
icon = "icons/ornament.png"
form = "create"
settings = "ornament.schema.json"
shortcut = "Ctrl+Shift+O"

[[tip]]
text = "**Fill with Ornament** fills any shape you select."
tool = "ornament"
picture = "tips/fill.svg"

[[setting]]
key = "gemini_api_key"
name = "Gemini API key"
secret = true
"#;

    #[test]
    fn a_module_file_reads_its_tools_and_settings() {
        let file = ModuleFile::parse(ONE_TOOL).unwrap();
        assert_eq!(file.tools.len(), 1);
        let tool = &file.tools[0];
        assert_eq!(tool.page, PageKind::Design);
        assert_eq!(tool.form, FormKind::Create);
        assert_eq!(tool.after.as_deref(), Some("draw_star"));
        assert_eq!(tool.icon.as_deref(), Some("icons/ornament.png"));
        assert_eq!(tool.shortcut.as_deref(), Some("Ctrl+Shift+O"));
        assert_eq!(file.tips[0].tool.as_deref(), Some("ornament"));
        assert_eq!(file.tips[0].picture.as_deref(), Some("tips/fill.svg"));
        assert_eq!(file.settings[0].key, "gemini_api_key");
        assert!(file.settings[0].secret);
    }

    #[test]
    fn a_newer_protocol_asks_for_a_newer_powerwhittle() {
        let why =
            ModuleFile::parse(&ONE_TOOL.replace("protocol = 1", "protocol = 99")).unwrap_err();
        assert!(why.contains("newer PowerWhittle"), "{why}");
    }

    #[test]
    fn odd_ids_files_and_repeats_are_refused_with_why() {
        let cases = [
            (
                ONE_TOOL.replace("\"ornament\"", "\"Big-Frame\""),
                "lower-case",
            ),
            (
                ONE_TOOL.replace("icons/ornament.png", "../../evil.png"),
                "odd icon file",
            ),
            (
                ONE_TOOL.replace("\"ornament.schema.json\"", "'C:\\x.json'"),
                "odd settings file",
            ),
            (
                format!("{ONE_TOOL}\n[[setting]]\nkey = \"gemini_api_key\"\nname = \"Again\""),
                "two settings",
            ),
            (
                ONE_TOOL.replace("page = \"design\"", "page = \"side\""),
                "does not read",
            ),
            (format!("{ONE_TOOL}\nsurprise = 1"), "does not read"),
            (
                ONE_TOOL.replace("tool = \"ornament\"", "tool = \"lost\""),
                "does not have",
            ),
            (
                ONE_TOOL.replace("tips/fill.svg", "/etc/x.svg"),
                "odd picture file",
            ),
        ];
        for (text, said) in cases {
            let why = ModuleFile::parse(&text).unwrap_err();
            assert!(why.contains(said), "{said}: {why}");
        }
    }

    #[test]
    fn a_module_asks_for_the_shared_google_key_by_name() {
        let file = ModuleFile::parse("protocol = 1\nuses = [\"google_ai_key\"]").unwrap();
        assert_eq!(file.uses, [Uses::GoogleAiKey]);
        assert_eq!(
            ModuleFile::parse("protocol = 1").unwrap().uses,
            [] as [Uses; 0]
        );
        let why = ModuleFile::parse("protocol = 1\nuses = [\"bank_card\"]").unwrap_err();
        assert!(why.contains("does not read"), "{why}");
        for own in ["google_ai_key", "ai_pictures_left"] {
            let why = ModuleFile::parse(&format!(
                "protocol = 1\n[[setting]]\nkey = \"{own}\"\nname = \"Key\"\nsecret = true"
            ))
            .unwrap_err();
            assert!(why.contains("PowerWhittle's own"), "{own}: {why}");
        }
    }

    #[test]
    fn a_module_may_bring_settings_without_tools() {
        let file = ModuleFile::parse("protocol = 1").unwrap();
        assert!(file.tools.is_empty() && file.settings.is_empty());
    }
}

# Writing a module

A module adds tools to PowerWhittle that look and work like its own. It is an add-on whose
`addon.toml` says `kind = "module"`, with a `module.toml` beside it and either a plain Lua
script or a program that does the work. ADR 0004 says why it is built this way.

Modules are for new tools. A tool can start as a module, be tried out and shipped on its own,
and later be adopted into PowerWhittle as a built-in tool ([Migrate it into
PowerWhittle](#migrate-it-into-powerwhittle)). The tools already built in stay as they are.

Two complete examples of the same tool, Frame Selection, are in `crates/modules/examples`:
`frame-lua` written in Lua and `frame-rust` written in Rust. Apart from their code they hold
the same files, and the tests in `crates/modules/tests/examples.rs` read and run both the way
PowerWhittle does. Start by copying one.

**Lua or Rust?** Write it in Lua when the tool only works on the selected vectors and its
settings: there is nothing to build, and one script runs on every system. Write it in Rust
when it needs a file, a web service (an API key from Settings ▸ Modules), a model or heavy
work, or when it should become a built-in tool later without a rewrite.

## The folder

    addon.toml           id, name, version, program, as for any add-on
    module.toml          the tools and the module's own settings
    frame.png            each tool's button picture (optional)
    frame.schema.json    each tool's form settings, as a JSON schema (optional)
    pictures/            its forms' measurement pictures, and any other picture it names
    tips/                pictures drawn for its tips (optional)
    themes/3d/           its pictures for an icon theme's set, by the set's folder name
    frame.lua            its script, when written in Lua (module.toml: script = "frame.lua")
    program              its program, when written in Rust (program.exe on Windows)
    words/en.ftl         its words (words/ru.ftl and so on for other languages)
    help/<tool id>.md    each tool's help page, written like PowerWhittle's own
    help/pictures/       the pictures its pages show, as pictures/<path>

`module.toml` is described at the top of `crates/modules/src/manifest.rs`: each `[[tool]]`
gives its id, name, tooltip, page (`design` or `toolpaths`), the tool group its button joins
(by the group's English name, such as `Create Vectors` or `Holes`), the tool it sits after,
its icon and settings files, and whether its form **Creates** or **Applies**. A tool whose
group is not there goes in the page's first group, and the status bar says so at start-up.

A `[[tool]]` may also suggest a `shortcut` (`Ctrl+Shift+O`). It is kept only when no built-in
action or other tool has those keys; otherwise the tool has none, the status bar says whose
they are, and the user can give it one in Edit ▸ Options ▸ Mouse and Shortcuts. Each `[[tip]]`
is a Did You Know? tip: its `text` (Markdown), the `tool` it is about (its icon is the tip's
picture and its help page Tell me more) and an optional `picture` drawn for it.

A tool's command id is `module_<module id>_<tool id>`, with `-` made `_`.

**Words.** `words/<language>.ftl` holds the module's words in that language, keyed as
PowerWhittle's are: `tools-module-<module id>-<tool id>` names a tool (hyphens throughout) and
`tooltip-module-...` says what it does; a form setting's words use the same `setting-` keys
PowerWhittle writes for its own (`crates/i18n`, `text_key`). A module's words only fill in keys
PowerWhittle has no words for: they never change one of its own. Without words, the tool's name
and tooltip from `module.toml` show.

**Help.** `help/<tool id>.md` is the tool's help page, with the same header as PowerWhittle's
pages (`reviewed:`, `see-also:`). Its `pictures/<path>` are read from `help/pictures/<path>`. It
shows in the help browser, its search and side bar, and Help on This Tool, like any tool's.

**Pictures.** Every `.svg`, `.png` and `.bmp` in the module's folder (but `help/` and
`themes/`) is found by `modules/<module id>/<its path>`, and a form's `x-diagram` and `x-icon`
name files in the module's folder, made into that key when the module is read. A measurements
picture is drawn in PowerWhittle's style: magenta hairlines, each letter a
`<path class="label" data-text="H">` so PowerWhittle draws it at the user's text size, the same
letter as the setting's `x-dim`.

**Icon themes.** `themes/<set>/` holds the module's own pictures for an icon theme's set, laid
out as its folder, `<set>` being the set's folder in its theme (what Options keeps after the
`/`): with the 3D Icons theme's **3D** set picked, `themes/3d/frame.png` draws `frame.png`'s
button. A picture the set has no version of keeps its flat one.

## What a tool is handed, and answers

Each time a tool is used, its module is handed one request: the tool's id, its form settings
(`params`), the module's own settings, the material's size, the job's units and the selected
vectors, all in millimetres. It answers with the vectors it made, or an `error` in the user's
words saying what to do. PowerWhittle adds what it made to the job and selects it; a tool whose
form **Applies** replaces the selected vectors with them. A path is kept as PowerWhittle keeps
it in a job file:

    { "start": [0, 0], "closed": true,
      "segments": [ { "kind": "line", "to": [10, 0] }, { "kind": "line", "to": [10, 20] } ] }

## Drawing with Google AI

A module whose tools ask Google AI for pictures names the person's shared key instead of
asking for one of its own: `uses = ["google_ai_key"]` at the top of `module.toml`. The key is
saved once in Edit ▸ Options ▸ Google AI (in the computer's password store) for every tool that
draws with Google. With it, the request's `settings` also hold:

- `google_ai_key`: the key. A tool is not run at all while none is saved; PowerWhittle says
  where to add it.
- `ai_pictures_left`: how many pictures it may still ask for today under the person's daily
  limit, or `null` for no limit. A tool is not run once none are left.

The reply says how many pictures it asked Google for in `ai_pictures_made`, even when it then
answers with an `error`: they count against the day. Ask for no more than `ai_pictures_left`.
No module may name `google_ai_key` or `ai_pictures_left` as a setting of its own.

## Write it in Lua

1. Copy `crates/modules/examples/frame-lua` and change `id` and `name` in `addon.toml` (no
   `program`), and the tools in `module.toml`, which names the script: `script = "frame.lua"`.
2. In the script, define `function run(request)`. It gets the request as a Lua table and
   returns `{ vectors = { ... } }`. To refuse, call `error("Select a shape first.", 0)`: the
   words are shown as the tool's error and nothing changes.
3. It is plain Lua 5.4 with `string`, `table`, `math` and `utf8`, in the sandbox gadgets use:
   no files, programs, network or `require`, and it is stopped if it runs too long or uses
   too much memory (the gadget limits in Edit ▸ Options ▸ Advanced).
4. Put the folder in your add-ons folder (`addons/<id>/`, with an `installed.json` as the
   Add-ons window writes it) and start PowerWhittle; until it is signed it is not used, so try
   it as an official module or from a test like `tests/examples.rs`.

## Write it in Rust

1. Copy `crates/modules/examples/frame-rust` and make it a Cargo project of its own, with
   `powerwhittle-core` and `powerwhittle-modules` (from the PowerWhittle repository) and
   `serde_json` as its dependencies. Its `addon.toml` names the program: `program =
   "frame-module"` (`.exe` is added on Windows).
2. `main` is one call: `powerwhittle_modules::protocol::serve(|request| ...)`. It reads the
   request, hands it to your closure, and writes back the vectors it returns, or the `Err`
   words as the tool's error.
3. Keep the work in a function that takes and gives PowerWhittle's own types
   (`&[Path]`, numbers, `Result<Vec<Path>, String>`), as `frame` does in the example: that is
   what moves into PowerWhittle unchanged later.
4. Build it for Windows, Linux and both Macs, and release one `.zip` per platform, like the
   other add-ons.

### How the program is run

PowerWhittle starts the program in the module's folder with the argument `run`, writes one
request as JSON to its standard input, and reads one reply as JSON from its standard output
(`crates/modules/src/protocol.rs`). The request holds the tool's id, its form settings, the
module's own settings, the material's size and the selected vectors (millimetres). The reply
holds the vectors made, or an `error` in the user's words saying what to do. A failure written
to standard error is shown as the tool's error. A program is stopped after ten minutes.

`crates/modules/src/bin/module-test-program.rs` is a program written without `serve`, in under
70 lines, for a module written in another language; the module tests run it.

## Migrate it into PowerWhittle

When a module's tool is ready to ship with PowerWhittle itself, it becomes a built-in command,
and every file it brought moves to where PowerWhittle keeps its own. Nothing on screen changes
but its id (`module_frame_rust_frame` becomes `frame_selection`, say), so a user's shortcut,
favourite or saved form settings for it need setting again.

| The module's                         | Moves to                                                                   |
|--------------------------------------|----------------------------------------------------------------------------|
| `[[tool]]` id, name, group, `after`  | a command crate `crates/commands/<name>` (`impl Command`: `ID`, `Meta`), registered in `crates/app/src/commands.rs`; its button in `gui/tool_groups.rs` |
| `tooltip`                            | `crates/i18n/locales/en/tooltips.ftl`                                      |
| `shortcut`                           | `Meta::shortcut`                                                           |
| `*.schema.json`                      | the command's `Params` struct (`JsonSchema`), each setting a field with its `x-` marks |
| the program's `frame` function (Rust) | the command's `run`, unchanged                                            |
| the Lua `run` function               | the command's `run`, written again in Rust (the one step that is a rewrite) |
| its button picture, `themes/<set>/`  | `assets/icons/...` beside the group's icons, and the same path in each icon theme |
| `pictures/` (measurement pictures)   | `assets/icons/diagrams/`                                                   |
| `words/<language>.ftl`               | `crates/i18n/locales/<language>/tools.ftl` and the Translations repository |
| `help/<tool id>.md` and its pictures | `crates/help/pages/tools/<command id>.md` and `crates/help/pictures/`      |
| `[[tip]]`s                           | `crates/app/src/app/tips/list.rs`                                          |
| `[[setting]]`s (Settings ▸ Modules)  | a section of `Options` (`crates/app/src/options`), secrets kept out of backups as `crates/backup` lists them |

Then remove the module from the add-ons list (`addon::OFFICIAL`) and archive its repository, so
nobody installs both. The help rule and every other rule for a built-in tool apply from then
on.

## Not built yet

Asking before an unsigned module's program runs: until then, only signed modules are used.

A module is packed and released exactly like any other add-on: a `.zip` per platform on its
GitHub release, signed by the Sign add-ons workflow (repository topic `powerwhittle-addon`).

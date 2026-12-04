# Writing a module

A module adds tools to PowerWhittle that look and work like its own. It is an add-on whose
`addon.toml` says `kind = "module"`, with a `module.toml` beside it and a program that does the
work. ADR 0004 says why it is built this way.

## The folder

    addon.toml           id, name, version, program, as for any add-on
    module.toml          the tools and the module's own settings
    frame.png            each tool's button picture (optional)
    frame.schema.json    each tool's form settings, as a JSON schema (optional)
    pictures/            its forms' measurement pictures, and any other picture it names
    tips/                pictures drawn for its tips (optional)
    themes/3d/           its pictures for an icon theme's set, by the set's folder name
    program              the module's program (program.exe on Windows)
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

## The program

PowerWhittle starts the program in the module's folder with the argument `run`, writes one
request as JSON to its standard input, and reads one reply as JSON from its standard output
(`crates/modules/src/protocol.rs`). The request holds the tool's id, its form settings, the
module's own settings, the material's size and the selected vectors (millimetres). The reply
holds the vectors made, or an `error` in the user's words saying what to do. A failure written
to standard error is shown as the tool's error. A program is stopped after ten minutes.

`crates/modules/src/bin/module-test-program.rs` is a complete program in under 70 lines; the
module tests run it.

## Not built yet

Asking before an unsigned module's program runs: until then, only signed modules are used.

A module is packed and released exactly like any other add-on: a `.zip` per platform on its
GitHub release, signed by the Sign add-ons workflow (repository topic `powerwhittle-addon`).

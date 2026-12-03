# Writing a module

A module adds tools to PowerWhittle that look and work like its own. It is an add-on whose
`addon.toml` says `kind = "module"`, with a `module.toml` beside it and a program that does the
work. ADR 0004 says why it is built this way.

## The folder

    addon.toml           id, name, version, program, as for any add-on
    module.toml          the tools and the module's own settings
    frame.png            each tool's button picture (optional)
    frame.schema.json    each tool's form settings, as a JSON schema (optional)
    program              the module's program (program.exe on Windows)

`module.toml` is described at the top of `crates/modules/src/manifest.rs`: each `[[tool]]`
gives its id, name, tooltip, page (`design` or `toolpaths`), the tool group its button joins
(by the group's English name, such as `Create Vectors` or `Holes`), the tool it sits after,
its icon and settings files, and whether its form **Creates** or **Applies**. A tool whose
group is not there goes in the page's first group, and the status bar says so at start-up.

A tool's command id is `module_<module id>_<tool id>`, with `-` made `_`.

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

These come in the next pull requests of this work: help pages, icons by theme and Fluent words
that a module brings; Settings ▸ Modules for its own settings (such as an API key); asking
before an unsigned module's program runs.

A module is packed and released exactly like any other add-on: a `.zip` per platform on its
GitHub release, signed by the Sign add-ons workflow (repository topic `powerwhittle-addon`).

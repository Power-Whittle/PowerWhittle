# Modules: one description file, their own program, blended in at start-up

A tool that comes from outside PowerWhittle (a **Module**, see CONTEXT.md) is described once,
in its `module.toml`, and at start-up it joins the same registry and tool groups as the
built-in tools: named, placed, found, given its icon and tooltip by the same look-ups, so the
app cannot tell it from its own. Its work is done by the module's own program, started for
each run and spoken to over its standard input and output (`crates/modules`, protocol 1), or
by a plain Lua script run in the sandbox gadgets use, which is handed the same request and
answers with the same reply.

Why its own program and not a library loaded into PowerWhittle: a crash in a loaded library
closes PowerWhittle with the user's job open, and catching panics does not stop a segfault or
an abort. A program that fails only fails its tool, with a message, and is stopped after a
time limit if it hangs. The cost is a process start per run, which is small beside the work
these tools do (drawing on the web, image models).

Why a description file and not Rust code: built-in tools and modules then go through one
reader, so adopting a module's tool as a built-in later changes nothing on screen. A tool id
mistyped in a `module.toml` is reported when PowerWhittle starts, in the status bar, rather
than at compile time.

Why a Lua script as well: a small tool that only works on geometry needs no program built for
three systems. The sandbox has no files, programs or network, so a script can do no more than
its tool's own work; a tool that reaches a web service or a model is a program.

The built-in tools stay built in (Matthew, 2026-12-04: self-contained tools are not for the
tools already built). Modules are for new tools: one can be developed as a module, then
adopted into PowerWhittle as a built-in command when it is ready (docs/modules.md, "Migrate it
into PowerWhittle"); one written in Rust on PowerWhittle's own types moves without a rewrite.

Modules are packed, signed and installed exactly like any other add-on: a `.zip` from the
module's GitHub release with `kind = "module"` in its `addon.toml` (Matthew, 2026-12-03: no file
format of its own). Only modules signed with PowerWhittle's release key are used until
the ask-before-running step that unsigned gadgets have is built for modules too.

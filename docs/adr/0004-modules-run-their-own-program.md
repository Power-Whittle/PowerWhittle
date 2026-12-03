# Modules: one description file, their own program, blended in at start-up

A tool that comes from outside PowerWhittle (a **Module**, see CONTEXT.md) is described once,
in its `module.toml`, and at start-up it joins the same registry and tool groups as the
built-in tools: named, placed, found, given its icon and tooltip by the same look-ups, so the
app cannot tell it from its own. Its work is done by the module's own program, started for
each run and spoken to over its standard input and output (`crates/modules`, protocol 1).

Why its own program and not a library loaded into PowerWhittle: a crash in a loaded library
closes PowerWhittle with the user's job open, and catching panics does not stop a segfault or
an abort. A program that fails only fails its tool, with a message, and is stopped after a
time limit if it hangs. The cost is a process start per run, which is small beside the work
these tools do (drawing on the web, image models).

Why a description file and not Rust code: built-in tools and modules then go through one
reader, so moving a built-in tool into a module later changes nothing on screen. A tool id
mistyped in a `module.toml` is reported when PowerWhittle starts, in the status bar, rather
than at compile time.

The ~190 built-in tools stay where they are (Matthew, 2026-12-03: "build only the framework
for injection"). A built-in tool moves into its own module folder only when a thread is
already working on that tool, never as a sweep.

Modules are packed, signed and installed exactly like any other add-on: a `.zip` from the
module's GitHub release with `kind = "module"` in its `addon.toml` (Matthew, 2026-12-03: no file
format of its own). Only modules signed with PowerWhittle's release key are used until
the ask-before-running step that unsigned gadgets have is built for modules too.

//! Modules: tools that come from outside PowerWhittle and blend in with its own.
//!
//! A module is an add-on like any other (a signed `.zip` from its GitHub release, installed
//! from the Add-ons window) whose kind is `module`. Its
//! `module.toml` ([`manifest`]) says which tools it brings and where their buttons go, and its
//! own settings. When PowerWhittle starts, each tool joins the same registry as the built-in
//! ones ([`tool::ModuleTool`]) and its button joins its group in every window layout, so it
//! is named, found, placed and run like any other tool. The work is done by the module's
//! program, started for each run ([`protocol`]): it never runs inside PowerWhittle, so a crash
//! in it cannot close PowerWhittle with the job open.

pub mod ai;
pub mod load;
pub mod manifest;
pub mod protocol;
pub mod tool;

pub use load::{Module, Placement, read};
pub use manifest::{FILE, ModuleFile, PROTOCOL, PageKind};
pub use tool::{ModuleTool, Runner, Settings, command_id};

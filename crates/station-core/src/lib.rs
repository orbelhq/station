//! The engine of Orbel Station: it downloads the PHP runtime, finds the tools of the other languages, remembers the
//! projects and runs their servers.
//!
//! The desktop app is a thin layer over this crate, so everything here works and is tested without a window.

mod admin;
mod authority;
mod cli;
mod composer;
mod desktop;
mod domains;
mod download;
mod error;
mod home;
mod hosts;
mod language;
mod logs;
mod process;
mod project;
mod registry;
mod runtime;
mod saved;
mod server;
mod settings;
mod setup;
mod shell;
mod station;
mod tools;

pub use authority::Authority;
pub use cli::Cli;
pub use desktop::{open_in_editor, open_terminal};
pub use domains::Domains;
pub use download::Progress;
pub use error::{Error, Result};
pub use home::Home;
pub use hosts::hosts;
pub use language::{Language, LANGUAGES, PHP};
pub use logs::{Level, LogLine};
pub use project::{Engine, Project};
pub use registry::Registry;
pub use runtime::Runtime;
pub use server::Server;
pub use settings::Settings;
pub use setup::{create_project, install_dependencies, prepare};
pub use station::{ProjectState, RuntimeState, Station, Status};
pub use tools::{tools, Tool, ToolState, TOOLS};

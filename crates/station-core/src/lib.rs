//! The engine of Orbel Station: it downloads the PHP runtime, remembers the projects and runs their servers.
//!
//! The desktop app is a thin layer over this crate, so everything here works and is tested without a window.

mod admin;
mod domains;
mod error;
mod home;
mod language;
mod logs;
mod process;
mod project;
mod registry;
mod runtime;
mod server;
mod station;

pub use domains::{hosts, Domains};
pub use error::{Error, Result};
pub use home::Home;
pub use language::{Language, LANGUAGES, PHP};
pub use project::{Engine, Project};
pub use registry::Registry;
pub use runtime::Runtime;
pub use server::Server;
pub use station::{ProjectState, Station};

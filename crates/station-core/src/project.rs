use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::language::{Language, PHP};

/// An Orbel project known to the app: its folder, its language and version, its engine and its local port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub port: u16,
    /// Files written before other languages existed hold PHP projects.
    #[serde(default = "default_language")]
    pub language: String,
    /// The version of the language, such as `8.4`; files written before other languages call it `php`.
    #[serde(default = "default_version", alias = "php")]
    pub version: String,
    #[serde(default)]
    pub engine: Engine,
    /// When the project last started, in milliseconds since the Unix epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_started: Option<u64>,
}

/// What runs the project: the PHP runtime of the app, or Docker through the project's Capsule `compose.yaml`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    #[default]
    Native,
    Capsule,
}

fn default_language() -> String {
    PHP.name.to_owned()
}

fn default_version() -> String {
    PHP.default_version.to_owned()
}

/// The local domain of a project: its name in lowercase letters, digits and dashes, then `.test`. A name that has none
/// of them gives `project.test`.
pub fn domain_of(name: &str) -> String {
    let label: String = name
        .to_lowercase()
        .chars()
        .map(|char| if char.is_ascii_alphanumeric() { char } else { '-' })
        .collect();

    match label.trim_matches('-') {
        "" => "project.test".to_owned(),
        label => format!("{label}.test"),
    }
}

impl Project {
    /// The project's language; a name that this version of the app does not know reads as PHP.
    #[must_use]
    pub fn language(&self) -> &'static Language {
        Language::named(&self.language).unwrap_or(&PHP)
    }

    /// Moves to the default version of its language from one that the app no longer offers. A project in a language
    /// that this version of the app does not know keeps its version.
    pub(crate) fn leave_retired_version(&mut self) {
        if let Some(language) = Language::named(&self.language) {
            self.version = language.offered(&self.version).to_owned();
        }
    }

    #[must_use]
    pub fn url(&self) -> String {
        format!("http://localhost:{}", self.port)
    }

    #[must_use]
    pub fn domain(&self) -> String {
        domain_of(&self.name)
    }

    #[must_use]
    pub fn has_dependencies(&self) -> bool {
        self.path.join("vendor").join("autoload.php").is_file()
    }

    /// Whether Capsule wrote a `compose.yaml` in the project, so that it can run in Docker.
    #[must_use]
    pub fn has_compose(&self) -> bool {
        self.path.join("compose.yaml").is_file()
    }
}

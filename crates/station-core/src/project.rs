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
    /// The version of the language, such as `8.4`, empty when the computer has it and not the app; files written before
    /// other languages call it `php`.
    #[serde(default = "default_version", alias = "php")]
    pub version: String,
    #[serde(default)]
    pub engine: Engine,
    /// When the project last started, in milliseconds since the Unix epoch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_started: Option<u64>,
}

/// What runs the project: the runtime of the app or the tools of the computer, or Docker through the project's
/// `compose.yaml`, which Capsule writes in PHP.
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

    /// Whether its dependencies must be installed before it starts. Docker installs those of the image itself, but the
    /// Dockerfile of Capsule, in PHP, is one of them.
    #[must_use]
    pub fn lacks_dependencies(&self) -> bool {
        let language = self.language();
        let missing = language
            .dependencies
            .as_ref()
            .is_some_and(|dependencies| !self.path.join(dependencies.installed).exists());

        missing && (self.engine == Engine::Native || language.has_runtime())
    }

    /// Whether the project has a `compose.yaml`, so that it can run in Docker.
    #[must_use]
    pub fn has_compose(&self) -> bool {
        self.path.join("compose.yaml").is_file()
    }
}

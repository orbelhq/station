use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Error, Result, DEFAULT_PHP};

/// An Orbel project known to the app: its folder, its PHP version, its engine and the local port it answers on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    pub port: u16,
    #[serde(default = "default_php")]
    pub php: String,
    #[serde(default)]
    pub engine: Engine,
}

/// What runs the project: the PHP runtime of the app, or Docker through the project's Capsule `compose.yaml`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    #[default]
    Native,
    Capsule,
}

fn default_php() -> String {
    DEFAULT_PHP.to_owned()
}

impl Project {
    #[must_use]
    pub fn url(&self) -> String {
        format!("http://localhost:{}", self.port)
    }

    /// The local domain: the name in lowercase letters, digits and dashes, then `.test`.
    #[must_use]
    pub fn domain(&self) -> String {
        let label: String = self
            .name
            .to_lowercase()
            .chars()
            .map(|char| if char.is_ascii_alphanumeric() { char } else { '-' })
            .collect();

        format!("{}.test", label.trim_matches('-'))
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

/// Fails unless the folder holds a `composer.json` that requires `orbel/framework`.
pub(crate) fn ensure_orbel_project(path: &Path) -> Result<()> {
    let not_orbel = || Error::NotAnOrbelProject(path.to_path_buf());
    let manifest = std::fs::read_to_string(path.join("composer.json")).map_err(|_| not_orbel())?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest).map_err(|_| not_orbel())?;

    if manifest["require"]["orbel/framework"].is_string() {
        return Ok(());
    }

    Err(not_orbel())
}

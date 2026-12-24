use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::saved::save;
use crate::{Error, Result, PHP};

/// The choices the person makes in the Settings window, saved in `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The PHP version given to new projects.
    pub version: String,
    /// The folder where new projects are created.
    pub projects_folder: PathBuf,
    /// Whether the menu bar icon shows.
    pub menu_bar: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));

        Self {
            version: PHP.default_version.to_owned(),
            projects_folder: home.map(PathBuf::from).unwrap_or_default().join("Codes"),
            menu_bar: true,
        }
    }
}

impl Settings {
    /// Reads the settings file, or the defaults when it does not exist yet. A PHP version that the app no longer offers
    /// becomes the default one.
    pub fn load(file: &Path) -> Result<Self> {
        match std::fs::read_to_string(file) {
            Ok(json) => {
                let mut settings: Self = serde_json::from_str(&json)?;
                settings.version = PHP.offered(&settings.version).to_owned();

                Ok(settings)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error.into()),
        }
    }

    /// Saves the settings; the version must be one that PHP projects can run on.
    pub fn save(&self, file: &Path) -> Result<()> {
        if !PHP.supports(&self.version) {
            return Err(Error::UnsupportedVersion {
                language: PHP.label,
                version: self.version.clone(),
                available: PHP.versions.join(", "),
            });
        }

        save(file, self)
    }
}

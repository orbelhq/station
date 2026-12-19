use std::path::{Path, PathBuf};

/// The folder where Orbel Station keeps its runtimes and settings: `~/.orbel/station`.
#[derive(Debug, Clone)]
pub struct Home {
    root: PathBuf,
}

impl Home {
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The default folder in the user's home directory, or `None` when the system names no home directory.
    #[must_use]
    pub fn user() -> Option<Self> {
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;

        Some(Self::new(Path::new(&home).join(".orbel").join("station")))
    }

    #[must_use]
    pub fn runtimes(&self) -> PathBuf {
        self.root.join("runtimes")
    }

    /// The proxy, its certificate authority and its configuration for the `.test` domains.
    #[must_use]
    pub fn domains(&self) -> PathBuf {
        self.root.join("domains")
    }

    #[must_use]
    pub fn projects_file(&self) -> PathBuf {
        self.root.join("projects.json")
    }

    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }
}

use std::path::{Path, PathBuf};

use crate::project::domain_of;
use crate::saved::save;
use crate::{Engine, Error, Language, Project, Result};

/// The first port given to a project; each new project takes the next free one.
const FIRST_PORT: u16 = 8000;

/// The list of projects, saved in `projects.json` after every change.
#[derive(Debug)]
pub struct Registry {
    file: PathBuf,
    projects: Vec<Project>,
}

impl Registry {
    /// Reads the projects file, or starts an empty list when it does not exist yet. A project on a version that the
    /// app no longer offers, such as PHP 8.2, moves to the default one; the next change saves it.
    pub fn load(file: impl Into<PathBuf>) -> Result<Self> {
        let file = file.into();
        let mut projects: Vec<Project> = match std::fs::read_to_string(&file) {
            Ok(json) => serde_json::from_str(&json)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error.into()),
        };

        projects.iter_mut().for_each(Project::leave_retired_version);

        Ok(Self { file, projects })
    }

    #[must_use]
    pub fn projects(&self) -> &[Project] {
        &self.projects
    }

    pub fn find(&self, name: &str) -> Result<&Project> {
        self.projects
            .iter()
            .find(|project| project.name == name)
            .ok_or_else(|| Error::UnknownProject(name.to_owned()))
    }

    fn find_mut(&mut self, name: &str) -> Result<&mut Project> {
        self.projects
            .iter_mut()
            .find(|project| project.name == name)
            .ok_or_else(|| Error::UnknownProject(name.to_owned()))
    }

    /// Adds the Orbel project in `path` with a free port; adding a known folder again returns it unchanged.
    pub fn add(&mut self, path: &Path) -> Result<Project> {
        let path = path.canonicalize()?;
        let language = Language::of(&path).ok_or_else(|| Error::NotAnOrbelProject(path.clone()))?;

        if let Some(known) = self.projects.iter().find(|project| project.path == path) {
            return Ok(known.clone());
        }

        let project = Project {
            name: self.free_name(&path),
            port: self.free_port(),
            language: language.name.to_owned(),
            version: language.default_version.to_owned(),
            engine: Engine::Native,
            last_started: None,
            path,
        };
        self.projects.push(project.clone());
        self.save()?;

        Ok(project)
    }

    /// Changes the version a project runs on; it must be one of its language's versions.
    pub fn set_version(&mut self, name: &str, version: &str) -> Result<()> {
        let project = self.find_mut(name)?;
        let language = project.language();

        if !language.supports(version) {
            return Err(Error::UnsupportedVersion {
                language: language.label,
                version: version.to_owned(),
                available: language.versions.join(", "),
            });
        }

        version.clone_into(&mut project.version);

        self.save()
    }

    /// Changes what runs a project; Capsule needs the `compose.yaml` that `orbel capsule:install` writes.
    pub fn set_engine(&mut self, name: &str, engine: Engine) -> Result<()> {
        let project = self.find_mut(name)?;

        if engine == Engine::Capsule && !project.has_compose() {
            return Err(Error::NoCompose(name.to_owned()));
        }

        project.engine = engine;

        self.save()
    }

    /// Remembers when a project started, in milliseconds since the Unix epoch.
    pub fn set_last_started(&mut self, name: &str, at: u64) -> Result<()> {
        self.find_mut(name)?.last_started = Some(at);

        self.save()
    }

    /// Forgets a project; its folder stays on disk.
    pub fn remove(&mut self, name: &str) -> Result<()> {
        self.find(name)?;
        self.projects.retain(|project| project.name != name);

        self.save()
    }

    fn save(&self) -> Result<()> {
        save(&self.file, &self.projects)
    }

    fn free_name(&self, path: &Path) -> String {
        let base = path
            .file_name()
            .map_or_else(|| "project".to_owned(), |name| name.to_string_lossy().into_owned());
        // Two names may share a domain, such as `my_app` and `my-app`. One more candidate than there are projects: at
        // least one of them is free.
        let taken = |name: &str| self.projects.iter().any(|project| project.domain() == domain_of(name));

        (1..=self.projects.len() + 1)
            .map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") })
            .find(|name| !taken(name))
            .unwrap_or(base)
    }

    fn free_port(&self) -> u16 {
        let highest = self.projects.iter().map(|project| project.port).max();

        highest.map_or(FIRST_PORT, |port| port.saturating_add(1))
    }
}

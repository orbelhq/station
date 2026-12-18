use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{Home, Project, Registry, Result, Runtime, Server};

/// A project as the app shows it.
#[derive(Debug, Clone, Serialize)]
pub struct ProjectState {
    #[serde(flatten)]
    pub project: Project,
    pub url: String,
    pub running: bool,
}

/// The projects and the servers that run them. Slow work (downloads, Composer) happens outside, with `Runtime`.
#[derive(Debug)]
pub struct Station {
    runtimes: PathBuf,
    registry: Registry,
    servers: HashMap<String, Server>,
}

impl Station {
    pub fn open(home: &Home) -> Result<Self> {
        Ok(Self {
            runtimes: home.runtimes(),
            registry: Registry::load(home.projects_file())?,
            servers: HashMap::new(),
        })
    }

    pub fn projects(&mut self) -> Vec<ProjectState> {
        self.servers.retain(|_, server| server.is_running());

        self.registry
            .projects()
            .iter()
            .map(|project| ProjectState {
                project: project.clone(),
                url: project.url(),
                running: self.servers.contains_key(&project.name),
            })
            .collect()
    }

    pub fn project(&self, name: &str) -> Result<Project> {
        self.registry.find(name).cloned()
    }

    pub fn add(&mut self, path: &Path) -> Result<Project> {
        self.registry.add(path)
    }

    pub fn remove(&mut self, name: &str) -> Result<()> {
        self.stop(name);

        self.registry.remove(name)
    }

    /// Starts the project's server; the runtime and the project's dependencies must be installed first.
    pub fn start(&mut self, name: &str) -> Result<()> {
        let project = self.registry.find(name)?;

        if !self.servers.contains_key(name) {
            let server = Server::start(&Runtime::new(&self.runtimes, &project.php), project)?;
            self.servers.insert(name.to_owned(), server);
        }

        Ok(())
    }

    /// Changes the project's PHP version; a running server stops, since it runs the previous version.
    pub fn set_php(&mut self, name: &str, php: &str) -> Result<()> {
        self.registry.set_php(name, php)?;
        self.stop(name);

        Ok(())
    }

    pub fn stop(&mut self, name: &str) {
        if let Some(server) = self.servers.remove(name) {
            server.stop();
        }
    }

    pub fn stop_all(&mut self) {
        self.servers.clear();
    }

    #[must_use]
    pub fn logs(&self, name: &str) -> Vec<String> {
        self.servers.get(name).map(Server::logs).unwrap_or_default()
    }
}

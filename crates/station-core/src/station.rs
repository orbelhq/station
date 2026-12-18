use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{Domains, Engine, Home, Project, Registry, Result, Runtime, Server, PHP};

/// A project as the app shows it.
#[derive(Debug, Clone, Serialize)]
pub struct ProjectState {
    #[serde(flatten)]
    pub project: Project,
    pub url: String,
    pub running: bool,
    /// Whether the project can run in Docker: Capsule wrote its `compose.yaml`.
    pub has_compose: bool,
}

/// The projects and the servers that run them. Slow work (downloads, Composer) happens outside, with `Runtime`.
#[derive(Debug)]
pub struct Station {
    runtimes: PathBuf,
    registry: Registry,
    servers: HashMap<String, Server>,
    domains: Domains,
    proxy: Option<Server>,
}

impl Station {
    pub fn open(home: &Home) -> Result<Self> {
        let domains = Domains::new(home.domains());
        let frankenphp = Runtime::new(home.runtimes(), PHP.default_version).frankenphp();
        // A proxy that cannot start leaves the projects reachable on their ports.
        let proxy = domains.is_enabled().then(|| domains.proxy(&frankenphp).ok()).flatten();

        Ok(Self {
            runtimes: home.runtimes(),
            registry: Registry::load(home.projects_file())?,
            servers: HashMap::new(),
            domains,
            proxy,
        })
    }

    pub fn projects(&mut self) -> Vec<ProjectState> {
        let domains = self.domains.is_enabled();

        self.registry
            .projects()
            .iter()
            .map(|project| ProjectState {
                project: project.clone(),
                url: if domains {
                    format!("https://{}", project.domain())
                } else {
                    project.url()
                },
                running: self.servers.get_mut(&project.name).is_some_and(Server::is_running),
                has_compose: project.has_compose(),
            })
            .collect()
    }

    pub fn project(&self, name: &str) -> Result<Project> {
        self.registry.find(name).cloned()
    }

    pub fn add(&mut self, path: &Path) -> Result<Project> {
        let project = self.registry.add(path)?;
        self.follow_domains()?;

        Ok(project)
    }

    pub fn remove(&mut self, name: &str) -> Result<()> {
        self.stop(name);
        self.registry.remove(name)?;

        self.follow_domains()
    }

    #[must_use]
    pub fn domains_enabled(&self) -> bool {
        self.domains.is_enabled()
    }

    /// Turns on the `.test` domains; `frankenphp` is the installed runtime that runs the proxy.
    pub fn enable_domains(&mut self, frankenphp: &Path) -> Result<()> {
        self.domains.enable(frankenphp, self.registry.projects())?;

        self.restart_proxy()
    }

    fn follow_domains(&mut self) -> Result<()> {
        if !self.domains.is_enabled() {
            return Ok(());
        }

        self.domains.update(self.registry.projects())?;

        self.restart_proxy()
    }

    fn restart_proxy(&mut self) -> Result<()> {
        // The previous proxy must free port 443 before the next one starts.
        self.proxy = None;
        let frankenphp = Runtime::new(&self.runtimes, PHP.default_version).frankenphp();
        self.proxy = Some(self.domains.proxy(&frankenphp)?);

        Ok(())
    }

    /// Starts the project's server; the runtime and the project's dependencies must be installed first.
    pub fn start(&mut self, name: &str) -> Result<()> {
        let project = self.registry.find(name)?;

        if self.servers.get_mut(name).is_some_and(Server::is_running) {
            return Ok(());
        }

        // A server that stopped by itself stays until then, so that its logs show why.
        let server = Server::start(&Runtime::new(&self.runtimes, &project.version), project)?;
        self.servers.insert(name.to_owned(), server);

        Ok(())
    }

    /// Changes the project's language version; a running server stops, since it runs the previous version.
    pub fn set_version(&mut self, name: &str, version: &str) -> Result<()> {
        self.registry.set_version(name, version)?;
        self.stop(name);

        Ok(())
    }

    /// Changes what runs the project; a running server stops, since the other engine must start it.
    pub fn set_engine(&mut self, name: &str, engine: Engine) -> Result<()> {
        self.registry.set_engine(name, engine)?;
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
        self.proxy = None;
    }

    #[must_use]
    pub fn logs(&self, name: &str) -> Vec<String> {
        self.servers.get(name).map(Server::logs).unwrap_or_default()
    }
}

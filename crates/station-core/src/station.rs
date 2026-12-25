use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::logs::{now, LogLine};
use crate::server::{is_taken, PORT_IN_USE};
use crate::{Domains, Engine, Error, Home, Project, Registry, Result, Runtime, Server, Settings, PHP};

/// The PHP versions that earlier versions of the app installed and that it no longer offers.
const RETIRED_VERSIONS: [&str; 2] = ["8.2", "8.3"];

/// A project as the app shows it.
#[derive(Debug, Clone, Serialize)]
pub struct ProjectState {
    #[serde(flatten)]
    pub project: Project,
    pub url: String,
    pub status: Status,
    /// When the running server started, in milliseconds since the Unix epoch.
    pub started_at: Option<u64>,
    /// Why the server stopped by itself, when it did.
    pub failure: Option<String>,
    /// Whether the project can run in Docker: it has a `compose.yaml`.
    pub has_compose: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// The server runs but does not answer yet: its project is being built.
    Starting,
    Running,
    Stopped,
    /// The server stopped by itself; its logs show why.
    Failed,
}

/// A PHP version as the Runtimes page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuntimeState {
    pub version: String,
    pub installed: bool,
    /// The exact version of the installed binary, such as `8.4.29`.
    pub exact_version: Option<String>,
    /// How many projects run on this version.
    pub projects: usize,
}

/// The projects and the servers that run them. Slow work (downloads, Composer) happens outside, with `Runtime`.
#[derive(Debug)]
pub struct Station {
    runtimes: PathBuf,
    registry: Registry,
    servers: HashMap<String, Server>,
    /// The projects that did not start, as another program held their port, with the line that their logs show.
    refused: HashMap<String, LogLine>,
    domains: Domains,
    proxy: Option<Server>,
    settings_file: PathBuf,
    settings: Settings,
}

impl Station {
    pub fn open(home: &Home) -> Result<Self> {
        for version in RETIRED_VERSIONS {
            // Files that stay only take space: no project runs on them any more.
            let _ = Runtime::new(home.runtimes(), version).remove();
        }

        let domains = Domains::new(home.domains());
        // A failure leaves the domains off, and shows when the person turns them back on.
        let _ = domains.retire_unlimited_authority();
        let frankenphp = Runtime::new(home.runtimes(), PHP.default_version).frankenphp();
        // A proxy that cannot start leaves the projects reachable on their ports.
        let proxy = domains.is_enabled().then(|| domains.proxy(&frankenphp).ok()).flatten();

        Ok(Self {
            runtimes: home.runtimes(),
            registry: Registry::load(home.projects_file())?,
            servers: HashMap::new(),
            refused: HashMap::new(),
            domains,
            proxy,
            settings: Settings::load(&home.settings_file())?,
            settings_file: home.settings_file(),
        })
    }

    pub fn projects(&mut self) -> Vec<ProjectState> {
        let projects = self.registry.projects().to_vec();

        projects.into_iter().map(|project| self.state(project)).collect()
    }

    /// Whether the server of a project runs without answering yet.
    pub fn is_starting(&mut self, name: &str) -> Result<bool> {
        let project = self.project(name)?;

        Ok(self.state(project).status == Status::Starting)
    }

    fn state(&mut self, project: Project) -> ProjectState {
        let url = if self.domains.is_enabled() {
            format!("https://{}", project.domain())
        } else {
            project.url()
        };
        let server = self.servers.get_mut(&project.name);
        let server = server.map(|server| (server.is_running(), server.answers(project.port), &*server));
        let (status, started_at, failure) = match server {
            Some((false, _, server)) => (Status::Failed, None, Some(server.failure())),
            Some((true, false, server)) => (Status::Starting, Some(server.started_at()), None),
            Some((true, true, server)) => (Status::Running, Some(server.started_at()), None),
            None if self.refused.contains_key(&project.name) => (Status::Failed, None, Some(PORT_IN_USE.to_owned())),
            None => (Status::Stopped, None, None),
        };

        ProjectState {
            has_compose: project.has_compose(),
            project,
            url,
            status,
            started_at,
            failure,
        }
    }

    /// Every PHP version, newest first, with whether it is installed and how many projects run on it.
    #[must_use]
    pub fn runtimes(&self) -> Vec<RuntimeState> {
        PHP.versions
            .iter()
            .rev()
            .map(|version| {
                let runtime = Runtime::new(&self.runtimes, version);
                let projects = self.registry.projects().iter();

                RuntimeState {
                    version: (*version).to_owned(),
                    installed: runtime.is_installed(),
                    exact_version: runtime.is_installed().then(|| runtime.exact_version()).flatten(),
                    projects: projects.filter(|project| project.version == *version).count(),
                }
            })
            .collect()
    }

    /// Deletes a PHP version's files; a project that runs on it, or the `.test` proxy, must stop first.
    pub fn remove_runtime(&mut self, version: &str) -> Result<()> {
        let running: Vec<String> = self
            .registry
            .projects()
            .iter()
            .filter(|project| project.version == version && project.engine == Engine::Native)
            .filter(|project| self.servers.contains_key(&project.name))
            .map(|project| project.name.clone())
            .chain((self.proxy.is_some() && version == PHP.default_version).then(|| "the .test domains".to_owned()))
            .collect();

        if !running.is_empty() {
            return Err(Error::RuntimeInUse {
                language: PHP.label,
                version: version.to_owned(),
                projects: running.join(", "),
            });
        }

        Runtime::new(&self.runtimes, version).remove()
    }

    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: Settings) -> Result<()> {
        settings.save(&self.settings_file)?;
        self.settings = settings;

        Ok(())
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

    /// Starts the project's server; the runtime and the project's dependencies must be installed first. A project whose
    /// port is taken fails, as one whose server stops by itself.
    pub fn start(&mut self, name: &str) -> Result<()> {
        let project = self.registry.find(name)?;

        if self.servers.get_mut(name).is_some_and(Server::is_running) {
            return Ok(());
        }

        if project.engine == Engine::Native && is_taken(project.port) {
            let reason = format!(
                "Another program uses port {}: stop it, then start the project.",
                project.port
            );
            self.stop(name);
            self.refused.insert(name.to_owned(), LogLine::error(reason));

            return Ok(());
        }

        // A server that stopped by itself stays until then, so that its logs show why.
        let server = Server::start(&self.runtimes, project)?;
        self.refused.remove(name);
        self.servers.insert(name.to_owned(), server);

        self.registry.set_last_started(name, now())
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
        self.refused.remove(name);

        if let Some(server) = self.servers.remove(name) {
            server.stop();
        }
    }

    pub fn stop_all(&mut self) {
        self.servers.values_mut().for_each(Server::ask_to_stop);
        self.servers.clear();
        self.proxy = None;
    }

    #[must_use]
    pub fn logs(&self, name: &str) -> Vec<LogLine> {
        let refused = || self.refused.get(name).cloned().into_iter().collect();

        self.servers.get(name).map_or_else(refused, Server::logs)
    }
}

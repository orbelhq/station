use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use crate::process::command;

use crate::logs::{Level, LogLine, Logs};
use crate::{Engine, Error, Project, Result, Runtime};

/// Where Docker installs its command on macOS: an app started from the Dock does not have it in its `PATH`.
const DOCKER_FOLDERS: [&str; 3] = [
    "/usr/local/bin",
    "/opt/homebrew/bin",
    "/Applications/Docker.app/Contents/Resources/bin",
];

/// A running project: FrankenPHP in worker mode, restarted by FrankenPHP itself when a PHP file changes,
/// or the Capsule containers of the project, run by `docker compose`.
#[derive(Debug)]
pub struct Server {
    child: Child,
    logs: Logs,
    /// The project folder when Docker runs it: its containers must be stopped with `docker compose`.
    compose: Option<PathBuf>,
    started_at: u64,
}

impl Server {
    pub fn start(runtime: &Runtime, project: &Project) -> Result<Self> {
        let (command, compose) = match project.engine {
            Engine::Native => (frankenphp(runtime, project), None),
            Engine::Capsule => (compose_up(project), Some(project.path.clone())),
        };
        let capsule = compose.is_some();

        Self::spawn(command, compose).map_err(|error| match error {
            Error::Io(io) if capsule && io.kind() == ErrorKind::NotFound => Error::NoDocker,
            other => other,
        })
    }

    /// The proxy of the `.test` domains: FrankenPHP with the given Caddyfile.
    pub fn proxy(frankenphp: &Path, caddyfile: &Path) -> Result<Self> {
        let mut command = command(frankenphp);
        command
            .args(["run", "--adapter", "caddyfile", "--config"])
            .arg(caddyfile);

        Self::spawn(command, None)
    }

    fn spawn(mut command: Command, compose: Option<PathBuf>) -> Result<Self> {
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let logs = Logs::default();

        if let Some(stdout) = child.stdout.take() {
            logs.follow(stdout);
        }

        if let Some(stderr) = child.stderr.take() {
            logs.follow(stderr);
        }

        let started_at = crate::logs::now();

        Ok(Self {
            child,
            logs,
            compose,
            started_at,
        })
    }

    /// Whether the process still runs; a server that crashed reports `false`.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    #[must_use]
    pub fn logs(&self) -> Vec<LogLine> {
        self.logs.lines()
    }

    /// Why a server that stopped by itself stopped, in a few words when the reason is known: its last error,
    /// or else its last line.
    #[must_use]
    pub fn failure(&self) -> String {
        let lines = self.logs.lines();
        let last = lines
            .iter()
            .rev()
            .find(|line| line.level == Level::Error)
            .or(lines.last());

        match last {
            Some(line) if line.message.contains("address already in use") => "Port in use".to_owned(),
            Some(line) => line.message.clone(),
            None => "Stopped by itself".to_owned(),
        }
    }

    /// When the process started, in milliseconds since the Unix epoch: the time of its first line.
    #[must_use]
    pub fn started_at(&self) -> u64 {
        self.started_at
    }

    pub fn stop(mut self) {
        self.kill();
    }

    fn kill(&mut self) {
        // The containers outlive `docker compose up`: stop them first. A failure leaves them for Docker to show.
        if let Some(folder) = self.compose.take() {
            let _ = docker(&folder).args(["compose", "stop"]).output();
        }

        // The process may have exited already: there is nothing left to stop then.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.kill();
    }
}

fn frankenphp(runtime: &Runtime, project: &Project) -> Command {
    let mut command = command(runtime.frankenphp());
    command
        .args([
            "php-server",
            "--root",
            "public",
            "--worker",
            "public/index.php",
            "--watch",
        ])
        .args(["--listen", &format!("127.0.0.1:{}", project.port)])
        .current_dir(&project.path)
        .env("PHPRC", runtime.ini_folder())
        .env("APP_ENV", "local");

    command
}

/// `docker compose up` with the port and PHP version of the app: they win over the project's `.env`.
fn compose_up(project: &Project) -> Command {
    let mut command = docker(&project.path);
    command
        .args(["compose", "up", "--build"])
        .env("APP_PORT", project.port.to_string())
        .env("PHP_VERSION", &project.version);

    command
}

fn docker(folder: &Path) -> Command {
    let system = std::env::var_os("PATH").unwrap_or_default();
    let folders = std::env::split_paths(&system).chain(DOCKER_FOLDERS.iter().map(PathBuf::from));

    let mut command = command("docker");
    command
        .current_dir(folder)
        .env("PATH", std::env::join_paths(folders).unwrap_or(system));

    command
}

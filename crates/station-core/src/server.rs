use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use crate::logs::{Level, LogLine, Logs};
use crate::process::{ask_to_end, command, grouped, Ending};
use crate::tools::path_variable;
use crate::{Cli, Engine, Error, Project, Result, Runtime};

/// Why a project fails when another program holds its port.
pub(crate) const PORT_IN_USE: &str = "Port in use";

/// A running project: FrankenPHP in worker mode, restarted by FrankenPHP itself when a PHP file changes, `orbel serve`
/// in the other languages, or the containers of the project, run by `docker compose`.
#[derive(Debug)]
pub struct Server {
    child: Child,
    logs: Logs,
    /// The project folder when Docker runs it: its containers must be stopped with `docker compose`.
    compose: Option<PathBuf>,
    started_at: u64,
    /// Whether the server took a connection since it started: Go, Rust and Kotlin projects are built first.
    answered: bool,
    /// Set once the server is asked to stop.
    ending: Option<Ending>,
}

impl Server {
    /// Starts `project` with what the app installed in the `runtimes` folder.
    pub fn start(runtimes: &Path, project: &Project) -> Result<Self> {
        let (command, compose) = match project.engine {
            Engine::Capsule => (compose_up(project)?, Some(project.path.clone())),
            Engine::Native if project.language().has_runtime() => {
                (frankenphp(&Runtime::new(runtimes, &project.version), project), None)
            }
            Engine::Native => (Cli::new(runtimes).serve(project)?, None),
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
        let mut child = grouped(&mut command)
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
            answered: false,
            ending: None,
        })
    }

    /// Whether the process still runs; a server that crashed reports `false`.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Whether the server takes connections on `port`; once it did, it is not asked again.
    pub fn answers(&mut self, port: u16) -> bool {
        self.answered = self.answered || accepts(Ipv4Addr::LOCALHOST.into(), port);

        self.answered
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
        let in_use = |line: &LogLine| line.message.to_lowercase().contains("address already in use");

        // Among the last lines, as `go run` and Gradle add theirs after the reason.
        if lines.iter().rev().take(10).any(in_use) {
            return PORT_IN_USE.to_owned();
        }

        let last = lines
            .iter()
            .rev()
            .find(|line| line.level == Level::Error)
            .or(lines.last());

        last.map_or_else(|| "Stopped by itself".to_owned(), |line| line.message.clone())
    }

    /// When the process started, in milliseconds since the Unix epoch: the time of its first line.
    #[must_use]
    pub fn started_at(&self) -> u64 {
        self.started_at
    }

    /// Asks the server to stop without waiting for it: several servers then stop at once. It is asked once only, as a
    /// second signal would cut its last requests.
    pub fn ask_to_stop(&mut self) {
        if self.ending.is_none() {
            self.ending = ask_to_end(&mut self.child);
        }
    }

    pub fn stop(mut self) {
        self.kill();
    }

    fn kill(&mut self) {
        // The containers outlive `docker compose up`: stop them first. A failure leaves them for Docker to show.
        if let Some(folder) = self.compose.take() {
            let _ = docker(&folder).map(|mut docker| docker.args(["compose", "stop"]).output());
        }

        self.ask_to_stop();

        if let Some(ending) = self.ending.take() {
            ending.finish(&mut self.child);
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.kill();
    }
}

/// Whether a program listens on `port`, at any address that `localhost` names. The servers do not always refuse such a
/// port: FrankenPHP shares its port with another FrankenPHP.
pub(crate) fn is_taken(port: u16) -> bool {
    accepts(Ipv4Addr::LOCALHOST.into(), port) || accepts(Ipv6Addr::LOCALHOST.into(), port)
}

fn accepts(address: IpAddr, port: u16) -> bool {
    TcpStream::connect_timeout(&(address, port).into(), Duration::from_millis(100)).is_ok()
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

/// `docker compose up` with the port and PHP version of the app: they win over the project's `.env`. The `compose.yaml`
/// of Capsule reads `APP_PORT`, those of the other languages `PORT`.
fn compose_up(project: &Project) -> Result<Command> {
    let mut command = docker(&project.path)?;
    command
        .args(["compose", "up", "--build"])
        .env("APP_PORT", project.port.to_string())
        .env("PORT", project.port.to_string())
        .env("PHP_VERSION", &project.version);

    Ok(command)
}

fn docker(folder: &Path) -> Result<Command> {
    let mut command = command("docker");
    command.current_dir(folder).env("PATH", path_variable()?);

    Ok(command)
}

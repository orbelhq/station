use std::process::{Child, Command, Stdio};

use crate::logs::Logs;
use crate::{Project, Result, Runtime};

/// A running project: FrankenPHP in worker mode, restarted by FrankenPHP itself when a PHP file changes.
#[derive(Debug)]
pub struct Server {
    child: Child,
    logs: Logs,
}

impl Server {
    pub fn start(runtime: &Runtime, project: &Project) -> Result<Self> {
        let mut child = Command::new(runtime.frankenphp())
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
            .env("APP_ENV", "local")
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

        Ok(Self { child, logs })
    }

    /// Whether the process still runs; a server that crashed reports `false`.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    #[must_use]
    pub fn logs(&self) -> Vec<String> {
        self.logs.lines()
    }

    pub fn stop(mut self) {
        self.kill();
    }

    fn kill(&mut self) {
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

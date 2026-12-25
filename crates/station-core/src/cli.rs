//! The `orbel` command: it creates and serves the projects of the languages that run on the tools of the computer, so
//! that the app and a terminal do it in the same way.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use crate::download::{download, Progress};
use crate::process::{command, run};
use crate::runtime::{executable, make_executable};
use crate::setup::created;
use crate::tools::path_variable;
use crate::{Error, Language, Project, Result};

/// The release of the command that this version of the app was tested with.
const VERSION: &str = "0.5.1";
const RELEASES_URL: &str = "https://github.com/orbelhq/cli/releases/download";

/// The `orbel` command of the app, in the folder of the runtimes.
#[derive(Debug, Clone)]
pub struct Cli {
    program: PathBuf,
}

impl Cli {
    #[must_use]
    pub fn new(runtimes: &Path) -> Self {
        Self {
            program: runtimes.join(executable(&format!("orbel-{VERSION}"))),
        }
    }

    /// The file of the command, there once [`install`](Self::install) is done.
    #[must_use]
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Downloads the command when it is missing.
    pub fn install(&self) -> Result<()> {
        // Two projects that start at once: the second one waits, then finds a file that is complete.
        static TURN: Mutex<()> = Mutex::new(());
        let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);

        if self.program.is_file() {
            return Ok(());
        }

        let asset = asset_name(std::env::consts::OS, std::env::consts::ARCH).ok_or(Error::UnsupportedPlatform)?;
        self.program.parent().map_or(Ok(()), std::fs::create_dir_all)?;
        download(
            &format!("{RELEASES_URL}/v{VERSION}/{asset}"),
            &self.program,
            &Progress::none(),
        )?;

        make_executable(&self.program)
    }

    /// Creates the project `name` in `folder` from the skeleton of `language`.
    pub(crate) fn create_project(&self, folder: &Path, name: &str, language: &Language) -> Result<()> {
        let mut orbel = self.command(folder)?;
        orbel.args(["new", name, &format!("--lang={}", language.name)]);

        created(folder, name, || {
            run(&mut orbel, &format!("orbel new {name} --lang={}", language.name))
        })
    }

    /// The command that serves a project on its port; the variables win over the project's `.env`.
    pub(crate) fn serve(&self, project: &Project) -> Result<Command> {
        let mut orbel = self.command(&project.path)?;
        orbel
            .arg("serve")
            .env("HOST", "127.0.0.1")
            .env("PORT", project.port.to_string())
            .env("APP_ENV", "local");

        Ok(orbel)
    }

    fn command(&self, folder: &Path) -> Result<Command> {
        let mut orbel = command(&self.program);
        orbel.current_dir(folder).env("PATH", path_variable()?);

        Ok(orbel)
    }
}

/// The release asset for a system, as `std::env::consts` spells it.
fn asset_name(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("linux", "x86_64") => Some("orbel-linux-x86_64"),
        ("linux", "aarch64") => Some("orbel-linux-aarch64"),
        ("macos", "aarch64") => Some("orbel-macos-aarch64"),
        ("windows", "x86_64") => Some("orbel-windows-x86_64.exe"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_the_release_asset_of_each_supported_system() {
        assert_eq!(asset_name("macos", "aarch64"), Some("orbel-macos-aarch64"));
        assert_eq!(asset_name("linux", "x86_64"), Some("orbel-linux-x86_64"));
        assert_eq!(asset_name("windows", "x86_64"), Some("orbel-windows-x86_64.exe"));
        assert_eq!(asset_name("macos", "x86_64"), None);
    }

    #[cfg(unix)]
    #[test]
    fn it_leaves_no_folder_behind_a_creation_that_fails() {
        let root = tempfile::TempDir::new().unwrap();
        let (cli, folder) = (Cli::new(root.path()), root.path().join("projects"));
        let go = Language::named("go").unwrap();
        // An `orbel` that writes the folder of the project, says why it stops, then fails.
        std::fs::write(
            &cli.program,
            "#!/bin/sh\nmkdir \"$2\"\necho \"no network for $3\" >&2\nexit 1\n",
        )
        .unwrap();
        make_executable(&cli.program).unwrap();

        let failed = cli.create_project(&folder, "shop", go).unwrap_err();

        assert_eq!(
            failed.to_string(),
            "orbel new shop --lang=go failed: no network for --lang=go"
        );
        assert!(!folder.join("shop").exists());
    }
}

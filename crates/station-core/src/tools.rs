//! The programs of the computer that run Orbel projects in other languages than PHP, or in Docker.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::process::command;
use crate::{shell, Error, Result};

/// A program that the app looks for but does not install.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Tool {
    pub name: &'static str,
    /// The command to look for, and the argument that makes it print its version.
    pub command: &'static str,
    pub version_arg: &'static str,
    /// The oldest version that runs Orbel projects, when an older one cannot fetch by itself the one they name.
    pub oldest: Option<&'static str>,
    /// What it is for, shown when it is missing.
    pub purpose: &'static str,
    /// Where to get it.
    pub url: &'static str,
}

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "Go",
        command: "go",
        version_arg: "version",
        oldest: Some("1.21"),
        purpose: "Runs Orbel projects in Go",
        url: "https://go.dev/dl/",
    },
    Tool {
        name: "Node.js",
        command: "node",
        version_arg: "--version",
        oldest: Some("26"),
        purpose: "Runs Orbel projects in Node.js",
        url: "https://nodejs.org/en/download",
    },
    Tool {
        name: "Rust",
        command: "cargo",
        version_arg: "--version",
        oldest: None,
        purpose: "Runs Orbel projects in Rust",
        url: "https://rustup.rs",
    },
    Tool {
        name: "Java",
        command: "java",
        version_arg: "--version",
        oldest: Some("21"),
        purpose: "Runs Orbel projects in Kotlin",
        url: "https://adoptium.net/temurin/releases/?version=21",
    },
    Tool {
        name: "Git",
        command: "git",
        version_arg: "--version",
        oldest: None,
        purpose: "Creates projects in Go, Node.js, Rust and Kotlin",
        url: "https://git-scm.com/downloads",
    },
    Tool {
        name: "Docker",
        command: "docker",
        version_arg: "--version",
        oldest: None,
        purpose: "Runs projects with their compose.yaml",
        url: "https://docs.docker.com/get-started/get-docker/",
    },
];

/// Where these programs install themselves: a person who just did has no terminal that knows it yet. In that of Git, on
/// Windows, is the `sh` that Kotlin projects need.
const EXTRA_FOLDERS: &[&str] = if cfg!(windows) {
    &["~/.cargo/bin", "C:\\Program Files\\Git\\bin"]
} else {
    &[
        "/usr/local/bin",
        "/opt/homebrew/bin",
        // Homebrew leaves its rustup out of its common folder.
        "/opt/homebrew/opt/rustup/bin",
        "/usr/local/go/bin",
        "/Applications/Docker.app/Contents/Resources/bin",
        "~/.cargo/bin",
    ]
};

/// A tool as the app shows it: found with its version and location, or missing.
#[derive(Debug, Serialize)]
pub struct ToolState {
    #[serde(flatten)]
    pub tool: &'static Tool,
    pub version: Option<String>,
    pub path: Option<PathBuf>,
    /// Whether the version found cannot run Orbel projects.
    pub too_old: bool,
}

impl Tool {
    /// Looks for the tool in `folders`. One that prints no version is missing: macOS has a `java` and a `git` that only
    /// offer to install them.
    fn state(&'static self, folders: &[PathBuf]) -> ToolState {
        let path = find(self.command, folders);
        let version = path.as_deref().and_then(|path| version_of(path, self.version_arg));

        ToolState {
            tool: self,
            path: path.filter(|_| version.is_some()),
            too_old: version.as_deref().is_some_and(|version| self.is_too_old(version)),
            version,
        }
    }

    fn is_too_old(&self, version: &str) -> bool {
        self.oldest.is_some_and(|oldest| numbers(version) < numbers(oldest))
    }
}

/// Looks for every tool in the `PATH` and the folders where they usually install. It asks the terminal for its `PATH`
/// again, which a tool that was just installed may have changed.
#[must_use]
pub fn tools() -> Vec<ToolState> {
    shell::refresh();
    let folders = search_path();

    TOOLS.iter().map(|tool| tool.state(&folders)).collect()
}

/// Fails, with what to do, when the computer lacks the tool of `command` or has a version that is too old.
pub(crate) fn require(command: &str) -> Result<()> {
    let folders = search_path();

    TOOLS
        .iter()
        .find(|tool| tool.command == command)
        .map_or(Ok(()), |tool| usable(tool.state(&folders)))
}

fn usable(
    ToolState {
        tool, version, too_old, ..
    }: ToolState,
) -> Result<()> {
    let Tool { name, url, oldest, .. } = tool;
    let version = version.ok_or(Error::MissingTool { name, url })?;

    match oldest {
        Some(oldest) if too_old => Err(Error::OldTool { name, version, oldest }),
        _ => Ok(()),
    }
}

/// The folders of [`search_path`], as the `PATH` variable of a program that the app starts.
pub(crate) fn path_variable() -> Result<OsString> {
    std::env::join_paths(search_path()).map_err(|error| Error::Path(error.to_string()))
}

/// The folders of the `PATH`, the one of a terminal first, then the usual install folders, with `~` read as the home
/// folder.
#[must_use]
pub fn search_path() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let system = std::env::var_os("PATH").unwrap_or_default();
    let extra = EXTRA_FOLDERS
        .iter()
        .map(|folder| match (folder.strip_prefix("~/"), &home) {
            (Some(rest), Some(home)) => Path::new(home).join(rest),
            _ => PathBuf::from(folder),
        });

    let terminal = shell::path();

    std::env::split_paths(&terminal)
        .chain(std::env::split_paths(&system))
        .chain(extra)
        .collect()
}

/// The first `folders` entry that holds the `command` program.
#[must_use]
pub fn find(command: &str, folders: &[PathBuf]) -> Option<PathBuf> {
    let file = format!("{command}{}", std::env::consts::EXE_SUFFIX);

    folders
        .iter()
        .map(|folder| folder.join(&file))
        .find(|path| path.is_file())
}

/// The first version number, such as `1.25.5`, that the program prints.
fn version_of(path: &Path, arg: &str) -> Option<String> {
    let output = command(path).arg(arg).output().ok()?;

    version_in(&String::from_utf8_lossy(&output.stdout))
}

/// The first word that starts with a digit and holds a dot: `go1.25.5` and `v28.4.0,` read as versions too.
#[must_use]
pub fn version_in(text: &str) -> Option<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_start_matches(|c: char| !c.is_ascii_digit())
                .trim_end_matches(',')
        })
        .find(|word| word.starts_with(|c: char| c.is_ascii_digit()) && word.contains('.'))
        .map(str::to_owned)
}

/// The major and minor numbers of a version, to compare them; what is not a number counts as 0.
fn numbers(version: &str) -> (u32, u32) {
    let mut numbers = version.split('.').map(|part| part.parse().unwrap_or(0));

    (numbers.next().unwrap_or(0), numbers.next().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(command: &str, version: Option<&str>) -> Result<()> {
        let tool = TOOLS.iter().find(|tool| tool.command == command).unwrap();

        usable(ToolState {
            tool,
            version: version.map(str::to_owned),
            path: None,
            too_old: version.is_some_and(|version| tool.is_too_old(version)),
        })
    }

    #[test]
    fn it_refuses_a_tool_that_is_missing_or_too_old() {
        assert!(found("node", Some("26.15.1")).is_ok());
        assert!(found("go", Some("1.21.0")).is_ok());
        assert!(found("cargo", Some("1.60.0")).is_ok());
        assert_eq!(
            found("node", Some("22.24.0")).unwrap_err().to_string(),
            "Node.js 22.24.0 is too old: Orbel projects need Node.js 26 or later"
        );
        assert!(matches!(found("go", Some("1.9.7")), Err(Error::OldTool { .. })));
        assert!(matches!(
            found("java", None),
            Err(Error::MissingTool { name: "Java", .. })
        ));
    }

    #[test]
    fn the_programs_that_the_app_starts_get_every_folder_that_it_looks_in() {
        let path = path_variable().unwrap();

        assert_eq!(std::env::split_paths(&path).collect::<Vec<_>>(), search_path());
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_prints_no_version_is_missing() {
        let dir = tempfile::TempDir::new().unwrap();
        let java = dir.path().join("java");
        std::fs::write(&java, "#!/bin/sh\nexit 1\n").unwrap();
        crate::runtime::make_executable(&java).unwrap();
        let tool = TOOLS.iter().find(|tool| tool.command == "java").unwrap();

        let state = tool.state(&[dir.path().to_path_buf()]);

        assert_eq!((state.version, state.path), (None, None));
    }

    #[test]
    fn it_reads_the_version_that_each_tool_prints() {
        assert_eq!(
            version_in("go version go1.25.5 darwin/arm64").as_deref(),
            Some("1.25.5")
        );
        assert_eq!(version_in("cargo 1.92.0 (abc 2026-11-01)").as_deref(), Some("1.92.0"));
        assert_eq!(
            version_in("Docker version 28.4.0, build d8eb465").as_deref(),
            Some("28.4.0")
        );
        assert_eq!(version_in("v26.15.1").as_deref(), Some("26.15.1"));
        assert_eq!(version_in("openjdk 21.0.13.1 2026-11-17").as_deref(), Some("21.0.13.1"));
        assert_eq!(version_in("no version here"), None);
    }

    #[test]
    fn it_finds_a_program_in_the_given_folders() {
        let dir = tempfile::TempDir::new().unwrap();
        let program = dir.path().join(format!("tool{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&program, "").unwrap();
        let folders = [dir.path().join("missing"), dir.path().to_path_buf()];

        assert_eq!(find("tool", &folders), Some(program));
        assert_eq!(find("other", &folders), None);
    }
}

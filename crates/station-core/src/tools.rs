//! The programs that Orbel projects in other languages, or the Docker engine, need on the computer.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::process::command;

/// A program that the app looks for but does not install.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Tool {
    pub name: &'static str,
    /// The command to look for, and the argument that makes it print its version.
    pub command: &'static str,
    pub version_arg: &'static str,
    /// What it is for, shown when it is missing.
    pub purpose: &'static str,
    /// Where to get it.
    pub url: &'static str,
    pub optional: bool,
}

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "Go",
        command: "go",
        version_arg: "version",
        purpose: "Needed for Orbel projects in Go",
        url: "https://go.dev/dl/",
        optional: false,
    },
    Tool {
        name: "Rust",
        command: "cargo",
        version_arg: "--version",
        purpose: "Needed for Orbel projects in Rust",
        url: "https://rustup.rs",
        optional: false,
    },
    Tool {
        name: "Docker",
        command: "docker",
        version_arg: "--version",
        purpose: "Runs projects with Capsule",
        url: "https://docs.docker.com/get-started/get-docker/",
        optional: true,
    },
];

/// Where these programs install themselves: an app started from the Dock does not have them in its `PATH`.
pub const EXTRA_FOLDERS: [&str; 5] = [
    "/usr/local/bin",
    "/opt/homebrew/bin",
    "/usr/local/go/bin",
    "/Applications/Docker.app/Contents/Resources/bin",
    "~/.cargo/bin",
];

/// A tool as the app shows it: found with its version and location, or missing.
#[derive(Debug, Serialize)]
pub struct ToolState {
    #[serde(flatten)]
    pub tool: &'static Tool,
    pub version: Option<String>,
    pub path: Option<PathBuf>,
}

/// Looks for every tool in the `PATH` and the folders where they usually install.
#[must_use]
pub fn tools() -> Vec<ToolState> {
    TOOLS
        .iter()
        .map(|tool| {
            let path = find(tool.command, &search_path());
            let version = path.as_deref().and_then(|path| version_of(path, tool.version_arg));

            ToolState { tool, version, path }
        })
        .collect()
}

/// The folders of the `PATH`, then the usual install folders, with `~` read as the home folder.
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

    std::env::split_paths(&system).chain(extra).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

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

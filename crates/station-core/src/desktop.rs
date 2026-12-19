//! Opens a project folder in the person's code editor or in a terminal.

use std::path::Path;

use crate::process::command;
use crate::tools::{find, search_path};
use crate::{Error, Result};

/// Code editors with a command line launcher, tried in this order; the folder opens in the system's file
/// manager when none is installed.
const EDITORS: [&str; 4] = ["code", "cursor", "zed", "subl"];

/// Opens `folder` in the first code editor found.
pub fn open_in_editor(folder: &Path) -> Result<()> {
    let folders = search_path();
    let editor = EDITORS
        .iter()
        .find_map(|editor| find(editor, &folders).or_else(|| find(&format!("{editor}.cmd"), &folders)));

    match editor {
        Some(editor) => spawn(&editor.to_string_lossy(), &[folder.as_os_str()]),
        None => spawn(FILE_MANAGER, &[folder.as_os_str()]),
    }
}

/// Opens a terminal window in `folder`.
pub fn open_terminal(folder: &Path) -> Result<()> {
    let (program, args) = terminal(std::env::consts::OS);
    let mut all: Vec<&std::ffi::OsStr> = args.iter().map(std::ffi::OsStr::new).collect();
    all.push(folder.as_os_str());

    spawn(program, &all)
}

/// The program and the arguments, before the folder, that open a terminal on each system.
#[must_use]
pub fn terminal(os: &str) -> (&'static str, &'static [&'static str]) {
    match os {
        "macos" => ("open", &["-a", "Terminal"]),
        "windows" => ("cmd", &["/c", "start", "", "/d"]),
        _ => ("x-terminal-emulator", &["--working-directory"]),
    }
}

const FILE_MANAGER: &str = if cfg!(target_os = "macos") {
    "open"
} else if cfg!(windows) {
    "explorer"
} else {
    "xdg-open"
};

fn spawn(program: &str, args: &[&std::ffi::OsStr]) -> Result<()> {
    command(program)
        .args(args)
        .spawn()
        .map(drop)
        .map_err(|error| Error::Open(format!("{program}: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_opens_the_terminal_of_each_system() {
        assert_eq!(terminal("macos"), ("open", &["-a", "Terminal"][..]));
        assert_eq!(terminal("linux").0, "x-terminal-emulator");
        assert_eq!(terminal("windows").0, "cmd");
    }
}

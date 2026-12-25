//! The `PATH` of the person's terminal. An app started from the Dock or a menu does not have it, and version managers
//! of Node.js or Java are only found there.

use std::ffi::OsString;
use std::sync::{Mutex, PoisonError};

/// What the terminal said last: it takes a moment to open, and each start of a project needs it.
static KNOWN: Mutex<Option<OsString>> = Mutex::new(None);

/// The `PATH` of the terminal, or an empty one when it does not say.
pub(crate) fn path() -> OsString {
    KNOWN
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(|| ask().unwrap_or_default())
        .clone()
}

/// Asks the terminal again, for the next calls of [`path`].
pub(crate) fn refresh() {
    let path = ask().unwrap_or_default();

    *KNOWN.lock().unwrap_or_else(PoisonError::into_inner) = Some(path);
}

/// How long the shell gets to read its files: past it, the app does without them.
#[cfg(unix)]
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(5);

/// The `PATH` that the person's shell sets when a terminal opens, or `None` when it does not say.
#[cfg(unix)]
fn ask() -> Option<OsString> {
    path_of(&std::env::var_os("SHELL")?)
}

#[cfg(unix)]
fn path_of(shell: &std::ffi::OsStr) -> Option<OsString> {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;

    let mut shell = crate::process::command(shell)
        // Interactive and login, as a terminal opens it: each one reads its own files.
        .args(["-i", "-l", "-c", "/usr/bin/env"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let lines = BufReader::new(shell.stdout.take()?).lines();
    let (found, path) = std::sync::mpsc::channel();

    // On its own thread: a program that the files of the shell leave running may keep the output open.
    std::thread::spawn(move || {
        let line = lines
            .map_while(Result::ok)
            .find_map(|line| line.strip_prefix("PATH=").map(OsString::from));
        let _ = found.send(line);
    });

    let path = path.recv_timeout(PATIENCE).ok().flatten();
    let _ = shell.kill();
    let _ = shell.wait();

    path
}

/// Windows gives every app the `PATH` of the person.
#[cfg(not(unix))]
fn ask() -> Option<OsString> {
    None
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::runtime::make_executable;

    #[test]
    fn it_reads_the_path_that_the_shell_sets_among_what_it_prints() {
        let dir = tempfile::TempDir::new().unwrap();
        let shell = dir.path().join("shell");
        std::fs::write(
            &shell,
            "#!/bin/sh\necho Welcome\nPATH=/opt/node/bin:/usr/bin\nexport PATH\nexec \"$4\"\n",
        )
        .unwrap();
        make_executable(&shell).unwrap();

        assert_eq!(path_of(shell.as_os_str()), Some("/opt/node/bin:/usr/bin".into()));
        assert_eq!(path_of("/no/shell".as_ref()), None);
    }
}

use std::ffi::OsStr;
use std::process::{Child, Command};

use crate::{Error, Result};

/// A command for a program the app runs in the background. On Windows it gets no console window, which
/// would otherwise flash open for every server and every Composer run.
pub(crate) fn command(program: impl AsRef<OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    command
}

/// Runs `command` to its end; `name` is what the person reads when it fails, with what it wrote.
pub(crate) fn run(command: &mut Command, name: &str) -> Result<()> {
    let failed = |output: String| Error::Command {
        command: name.to_owned(),
        output,
    };
    let output = command.output().map_err(|error| failed(error.to_string()))?;

    if output.status.success() {
        return Ok(());
    }

    Err(failed(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// How long a server gets to answer its last requests before it is killed.
#[cfg(unix)]
const GRACE: std::time::Duration = std::time::Duration::from_secs(5);

/// Gives `command` a group of its own: `go run` or `docker compose` start other processes under theirs, and
/// [`ask_to_end`] must reach them all.
#[cfg(unix)]
pub(crate) fn grouped(command: &mut Command) -> &mut Command {
    use std::os::unix::process::CommandExt;

    command.process_group(0)
}

/// Windows finds the processes under another one by itself.
#[cfg(not(unix))]
pub(crate) fn grouped(command: &mut Command) -> &mut Command {
    command
}

/// The processes that were asked to stop, and when.
#[cfg(unix)]
#[derive(Debug)]
pub(crate) struct Ending {
    group: rustix::process::Pid,
    asked: std::time::Instant,
}

/// Windows has no signal that asks a program with no window to stop: `finish` does it all.
#[cfg(not(unix))]
#[derive(Debug)]
pub(crate) struct Ending {
    process: u32,
}

/// Asks the group of `child` to stop, without waiting for it. `None` when `child` ended already: its number may be the
/// one of another program by now.
#[cfg(unix)]
pub(crate) fn ask_to_end(child: &mut Child) -> Option<Ending> {
    use rustix::process::{kill_process_group, Pid, Signal};

    if !matches!(child.try_wait(), Ok(None)) {
        return None;
    }

    let group = Pid::from_child(child);
    let _ = kill_process_group(group, Signal::TERM);

    Some(Ending {
        group,
        asked: std::time::Instant::now(),
    })
}

#[cfg(not(unix))]
pub(crate) fn ask_to_end(child: &mut Child) -> Option<Ending> {
    matches!(child.try_wait(), Ok(None)).then(|| Ending { process: child.id() })
}

impl Ending {
    /// Waits for the end of `child` and of its whole group, and kills what is left after [`GRACE`].
    #[cfg(unix)]
    pub(crate) fn finish(&self, child: &mut Child) {
        use rustix::process::{kill_process_group, test_kill_process_group, Signal};

        while self.asked.elapsed() < GRACE {
            // Its end must be read, or it stays in the group.
            let ended = !matches!(child.try_wait(), Ok(None));

            if ended && test_kill_process_group(self.group).is_err() {
                return;
            }

            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        let _ = kill_process_group(self.group, Signal::KILL);
        let _ = child.wait();
    }

    /// Kills `child` and the processes under it.
    #[cfg(not(unix))]
    pub(crate) fn finish(&self, child: &mut Child) {
        let _ = command("taskkill")
            .args(["/T", "/F", "/PID", &self.process.to_string()])
            .output();
        let _ = child.kill();
        let _ = child.wait();
    }
}

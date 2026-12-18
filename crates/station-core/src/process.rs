use std::ffi::OsStr;
use std::process::Command;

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

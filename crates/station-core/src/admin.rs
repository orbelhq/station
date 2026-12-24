//! Steps that need the person's approval: the administrator password, or on macOS their own for a certificate.

use std::path::Path;
use std::process::Command;

use crate::{Error, Result};

/// Runs `script` as root after the system asks for the administrator password.
pub fn run_as_admin(script: &str) -> Result<()> {
    let output = if cfg!(target_os = "macos") {
        let escaped = script.replace('\\', "\\\\").replace('"', "\\\"");
        Command::new("osascript")
            .args([
                "-e",
                &format!("do shell script \"{escaped}\" with administrator privileges"),
            ])
            .output()?
    } else if cfg!(target_os = "linux") {
        Command::new("pkexec").args(["sh", "-c", script]).output()?
    } else if cfg!(windows) {
        return run_elevated_powershell(script);
    } else {
        return Err(Error::UnsupportedPlatform);
    };

    if output.status.success() {
        return Ok(());
    }

    Err(Error::Admin(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// Runs `script` in an elevated PowerShell after the user confirms the system prompt, and waits for it.
fn run_elevated_powershell(script: &str) -> Result<()> {
    let file = std::env::temp_dir().join("orbel-station-admin.ps1");
    std::fs::write(&file, format!("$ErrorActionPreference = 'Stop'\n{script}\n"))?;
    // Start-Process joins its arguments with spaces: the script path goes in double quotes in one string.
    let arguments = format!("-NoProfile -ExecutionPolicy Bypass -File \"{}\"", file.display()).replace('\'', "''");
    let launch = format!(
        "$p = Start-Process powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '{arguments}'; \
         exit $p.ExitCode"
    );
    let output = crate::process::command("powershell")
        .args(["-NoProfile", "-Command", &launch])
        .output()?;
    let _ = std::fs::remove_file(file);

    if output.status.success() {
        return Ok(());
    }

    Err(Error::Admin(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

/// Trusts `certificate` for the signed-in user on macOS, and adds it to their keychain: the proxy does not send it, so
/// the system must find it there. The system asks for the password in its own window:
/// it refuses to change trust settings from an administrator script, which has no window.
pub fn trust_as_user(certificate: &Path) -> Result<()> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let output = Command::new("security")
        .args(["add-trusted-cert", "-r", "trustRoot", "-k"])
        .arg(Path::new(&home).join("Library/Keychains/login.keychain-db"))
        .arg(certificate)
        .output()?;

    if output.status.success() {
        return Ok(());
    }

    Err(Error::Admin(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

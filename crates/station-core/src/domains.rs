use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use rcgen::{BasicConstraints, CertificateParams, DnType, IsCa, KeyPair, KeyUsagePurpose};

use crate::{Error, Project, Result, Server};

/// The lines of `/etc/hosts` between these marks belong to Orbel Station; the rest is never touched.
const BEGIN: &str = "# Orbel Station: begin";
const END: &str = "# Orbel Station: end";

/// Local domains: `https://<project>.test`, served by one FrankenPHP proxy on port 443 that forwards each
/// domain to its project's port. The certificates come from a local authority that the system trusts.
#[derive(Debug, Clone)]
pub struct Domains {
    folder: PathBuf,
}

impl Domains {
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self { folder: folder.into() }
    }

    /// Whether the domains were turned on: the proxy configuration exists once the setup succeeded.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.caddyfile_path().is_file()
    }

    /// The one-time setup, behind a single administrator prompt: creates the local authority, has the
    /// system trust it, lets the proxy listen on port 443 and writes the projects' domains to `/etc/hosts`.
    pub fn enable(&self, frankenphp: &Path, projects: &[Project]) -> Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        self.create_authority()?;
        std::fs::write(self.hosts_path(), hosts(&read_hosts(), projects))?;
        run_as_admin(&self.setup_script(frankenphp))?;
        trust_for_browsers(&self.certificate());
        std::fs::write(self.caddyfile_path(), self.caddyfile(projects))?;

        Ok(())
    }

    /// Follows a change in the projects: new domains go to `/etc/hosts`, which asks for the administrator
    /// password only when a domain is missing there.
    pub fn update(&self, projects: &[Project]) -> Result<()> {
        let current = read_hosts();

        if projects.iter().any(|project| !current.contains(&project.domain())) {
            std::fs::write(self.hosts_path(), hosts(&current, projects))?;
            run_as_admin(&self.hosts_script())?;
        }

        std::fs::write(self.caddyfile_path(), self.caddyfile(projects))?;

        Ok(())
    }

    /// Starts the proxy with `frankenphp`, the binary of an installed runtime.
    pub fn proxy(&self, frankenphp: &Path) -> Result<Server> {
        Server::proxy(frankenphp, &self.caddyfile_path())
    }

    /// The proxy configuration: one site per project, its certificate issued by the local authority.
    #[must_use]
    pub fn caddyfile(&self, projects: &[Project]) -> String {
        // Forward slashes: Windows accepts them, and the Caddyfile reads no escape in them.
        let quoted = |path: PathBuf| format!("\"{}\"", path.display().to_string().replace('\\', "/"));
        let mut config = format!(
            "{{\n\tadmin off\n\tstorage file_system {}\n\tskip_install_trust\n\tauto_https disable_redirects\n\
             \tpki {{\n\t\tca local {{\n\t\t\tname \"Orbel Station\"\n\t\t\troot {{\n\t\t\t\tformat pem_file\n\
             \t\t\t\tcert {}\n\t\t\t\tkey {}\n\t\t\t}}\n\t\t}}\n\t}}\n}}\n",
            quoted(self.folder.join("data")),
            quoted(self.certificate()),
            quoted(self.key()),
        );

        for project in projects {
            // Writing to a String cannot fail.
            let _ = write!(
                config,
                "\n{} {{\n\ttls internal\n\treverse_proxy 127.0.0.1:{}\n}}\n",
                project.domain(),
                project.port
            );
        }

        config
    }

    fn create_authority(&self) -> Result<()> {
        if self.certificate().is_file() {
            return Ok(());
        }

        let failed = |error: rcgen::Error| Error::Certificate(error.to_string());
        let key = KeyPair::generate().map_err(failed)?;
        let mut params = CertificateParams::default();
        params
            .distinguished_name
            .push(DnType::CommonName, "Orbel Station Local Authority");
        params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
        params.not_after = rcgen::date_time_ymd(2046, 1, 1);
        let certificate = params.self_signed(&key).map_err(failed)?;

        write_private(&self.key(), &key.serialize_pem())?;
        std::fs::write(self.certificate(), certificate.pem())?;

        Ok(())
    }

    fn setup_script(&self, frankenphp: &Path) -> String {
        let certificate = quote(&self.certificate());

        if cfg!(windows) {
            return format!(
                "certutil -addstore -f Root {certificate}\nif ($LASTEXITCODE) {{ exit 1 }}\n{}",
                self.hosts_script()
            );
        }

        if cfg!(target_os = "macos") {
            return format!(
                "security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain {certificate} && {}",
                self.hosts_script()
            );
        }

        format!(
            "for anchors in /usr/local/share/ca-certificates /etc/pki/ca-trust/source/anchors \
             /etc/ca-certificates/trust-source/anchors; do [ -d \"$anchors\" ] && \
             cp {certificate} \"$anchors/orbel-station.crt\" && break; done; \
             (update-ca-certificates || update-ca-trust || trust extract-compat) >/dev/null 2>&1; \
             setcap cap_net_bind_service=+ep {} && {}",
            quote(frankenphp),
            self.hosts_script()
        )
    }

    fn hosts_script(&self) -> String {
        if cfg!(windows) {
            return format!(
                "Copy-Item -Force {} {}",
                quote(&self.hosts_path()),
                quote(&hosts_file())
            );
        }

        let copy = format!("cp {} /etc/hosts", quote(&self.hosts_path()));

        if cfg!(target_os = "macos") {
            return format!("{copy} && dscacheutil -flushcache && killall -HUP mDNSResponder");
        }

        copy
    }

    fn certificate(&self) -> PathBuf {
        self.folder.join("authority.crt")
    }

    fn key(&self) -> PathBuf {
        self.folder.join("authority.key")
    }

    fn hosts_path(&self) -> PathBuf {
        self.folder.join("hosts")
    }

    fn caddyfile_path(&self) -> PathBuf {
        self.folder.join("Caddyfile")
    }
}

/// `current` (the text of `/etc/hosts`) with the Orbel Station block replaced by the projects' domains.
#[must_use]
pub fn hosts(current: &str, projects: &[Project]) -> String {
    let mut text = String::new();
    let mut inside = false;

    for line in current.lines() {
        match line.trim() {
            BEGIN => inside = true,
            END => inside = false,
            _ if !inside => {
                let _ = writeln!(text, "{line}");
            }
            _ => {}
        }
    }

    let _ = writeln!(text, "{BEGIN}");

    for project in projects {
        let _ = writeln!(text, "127.0.0.1 {0}\n::1 {0}", project.domain());
    }

    let _ = writeln!(text, "{END}");

    text
}

fn hosts_file() -> PathBuf {
    if cfg!(windows) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());

        return Path::new(&root)
            .join("System32")
            .join("drivers")
            .join("etc")
            .join("hosts");
    }

    PathBuf::from("/etc/hosts")
}

fn read_hosts() -> String {
    std::fs::read_to_string(hosts_file()).unwrap_or_default()
}

/// Runs `script` as root after the system asks for the administrator password.
fn run_as_admin(script: &str) -> Result<()> {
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

/// Browsers on Linux read their own certificate store: add the authority there when `certutil` exists.
fn trust_for_browsers(certificate: &Path) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let store = Path::new(&home).join(".pki").join("nssdb");

    if cfg!(target_os = "linux") && store.is_dir() {
        // Without certutil the browsers show a warning once; the domains still work.
        let _ = Command::new("certutil")
            .arg("-d")
            .arg(format!("sql:{}", store.display()))
            .args(["-A", "-t", "C,,", "-n", "Orbel Station"])
            .arg("-i")
            .arg(certificate)
            .output();
    }
}

/// A path in single quotes for the administrator script: PowerShell doubles a quote inside, `sh` closes and reopens.
fn quote(path: &Path) -> String {
    let inner = if cfg!(windows) { "''" } else { "'\\''" };

    format!("'{}'", path.display().to_string().replace('\'', inner))
}

fn write_private(path: &Path, content: &str) -> Result<()> {
    std::fs::write(path, content)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }

    Ok(())
}

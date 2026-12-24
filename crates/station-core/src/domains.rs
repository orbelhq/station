use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::admin::{run_as_admin, trust_as_user};
use crate::authority::Authority;
use crate::hosts::{gives, hosts, hosts_file, read_hosts};
use crate::{Project, Result, Server};

/// The name of the authority of version 0.1.0, which the system stops trusting when the domains are turned back on.
const UNLIMITED_AUTHORITY: &str = "Orbel Station Local Authority";

/// Local domains: `https://<project>.test`, served by one FrankenPHP proxy on port 443 that forwards each
/// domain to its project's port. The certificates come from a local authority that the system trusts.
#[derive(Debug, Clone)]
pub struct Domains {
    folder: PathBuf,
    authority: Authority,
}

impl Domains {
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        let folder = folder.into();

        Self {
            authority: Authority::new(&folder),
            folder,
        }
    }

    /// Whether the domains were turned on: the proxy configuration exists once the setup succeeded. Those of version
    /// 0.1.0 count as off, since their authority could sign for any domain.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.caddyfile_path().is_file() && !self.authority.is_unlimited()
    }

    /// Deletes what version 0.1.0 set up: its authority, and the certificates and keys that came from it. The domains
    /// work again, with a limited authority, once the person turns them back on.
    pub fn retire_unlimited_authority(&self) -> Result<()> {
        if !self.authority.is_unlimited() {
            return Ok(());
        }

        if self.caddyfile_path().is_file() {
            std::fs::remove_file(self.caddyfile_path())?;
        }

        if self.data_path().is_dir() {
            std::fs::remove_dir_all(self.data_path())?;
        }

        self.authority.delete_unlimited()
    }

    /// The one-time setup, behind a single administrator prompt: creates the local authority, has the
    /// system trust it, lets the proxy listen on port 443 and writes the projects' domains to `/etc/hosts`.
    pub fn enable(&self, frankenphp: &Path, projects: &[Project]) -> Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        self.retire_unlimited_authority()?;
        self.authority.create()?;
        std::fs::write(self.hosts_path(), hosts(&read_hosts(&hosts_file())?, projects))?;

        if cfg!(target_os = "macos") {
            trust_as_user(&self.authority.certificate())?;
        }

        run_as_admin(&self.setup_script(frankenphp))?;
        trust_for_browsers(&self.authority.certificate());
        std::fs::write(self.caddyfile_path(), self.caddyfile(projects))?;

        Ok(())
    }

    /// Follows a change in the projects: new domains go to `/etc/hosts`, which asks for the administrator
    /// password only when a domain is missing there.
    pub fn update(&self, projects: &[Project]) -> Result<()> {
        let current = read_hosts(&hosts_file())?;

        if projects.iter().any(|project| !gives(&current, &project.domain())) {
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

    /// The proxy configuration: one site per project, its certificate issued by the local authority. It answers this
    /// computer alone; macOS lets a program without privileges take port 443 only on every address, hence a filter.
    /// A project gets its own address as the host: an Orbel API in debug refuses the names it does not know.
    #[must_use]
    pub fn caddyfile(&self, projects: &[Project]) -> String {
        // Forward slashes: Windows accepts them, and the Caddyfile reads no escape in them.
        let quoted = |path: PathBuf| format!("\"{}\"", path.display().to_string().replace('\\', "/"));
        let mut config = format!(
            "{{\n\tadmin off\n\tstorage file_system {}\n\tskip_install_trust\n\tauto_https disable_redirects\n\
             \tpki {{\n\t\tca local {{\n\t\t\tname \"Orbel Station\"\n\t\t\troot {{\n\t\t\t\tformat pem_file\n\
             \t\t\t\tcert {}\n\t\t\t}}\n\t\t\tintermediate {{\n\t\t\t\tformat pem_file\n\
             \t\t\t\tcert {}\n\t\t\t\tkey {}\n\t\t\t}}\n\t\t}}\n\t}}\n}}\n",
            quoted(self.data_path()),
            quoted(self.authority.certificate()),
            quoted(self.authority.issuer_certificate()),
            quoted(self.authority.issuer_key()),
        );

        for project in projects {
            // Writing to a String cannot fail.
            let _ = write!(
                config,
                "\n{} {{\n\ttls internal\n\t@outside not remote_ip 127.0.0.0/8 ::1\n\tabort @outside\n\
                 \treverse_proxy 127.0.0.1:{} {{\n\t\theader_up Host {{upstream_hostport}}\n\t}}\n}}\n",
                project.domain(),
                project.port
            );
        }

        config
    }

    fn setup_script(&self, frankenphp: &Path) -> String {
        let certificate = quote(&self.authority.certificate());

        if cfg!(windows) {
            return format!(
                "certutil -delstore Root '{UNLIMITED_AUTHORITY}'\n\
                 certutil -addstore -f Root {certificate}\nif ($LASTEXITCODE) {{ exit 1 }}\n{}",
                self.hosts_script()
            );
        }

        // macOS trusts the authority before, in the user's session: see `trust_as_user`.
        if cfg!(target_os = "macos") {
            return self.hosts_script();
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

    /// Where the proxy keeps the certificates of the projects.
    fn data_path(&self) -> PathBuf {
        self.folder.join("data")
    }

    fn hosts_path(&self) -> PathBuf {
        self.folder.join("hosts")
    }

    fn caddyfile_path(&self) -> PathBuf {
        self.folder.join("Caddyfile")
    }
}

/// Browsers on Linux read their own certificate store: add the authority there when `certutil` exists.
fn trust_for_browsers(certificate: &Path) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let store = Path::new(&home).join(".pki").join("nssdb");

    if cfg!(target_os = "linux") && store.is_dir() {
        let database = format!("sql:{}", store.display());
        // Version 0.1.0 added its authority, which could sign for any domain, as "Orbel Station".
        let _ = Command::new("certutil")
            .args(["-D", "-d", &database, "-n", "Orbel Station"])
            .output();
        // Without certutil the browsers show a warning once; the domains still work.
        let _ = Command::new("certutil")
            .args(["-d", &database])
            .args(["-A", "-t", "C,,", "-n", "Orbel Station .test Authority"])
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_administrator_script_leaves_the_trust_to_the_user_on_macos() {
        let script = Domains::new("/tmp/domains").setup_script(Path::new("/tmp/frankenphp"));

        assert_eq!(cfg!(target_os = "macos"), !script.contains("authority.crt"));
        assert!(script.contains("hosts"));
    }
}

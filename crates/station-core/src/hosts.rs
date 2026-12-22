use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::{Error, Project, Result};

/// The lines of `/etc/hosts` between these marks belong to Orbel Station; the rest is never touched.
const BEGIN: &str = "# Orbel Station: begin";
const END: &str = "# Orbel Station: end";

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

/// Whether a line of the hosts file gives an address to this very domain, not to a longer one.
pub fn gives(hosts: &str, domain: &str) -> bool {
    hosts
        .lines()
        .filter_map(|line| line.split('#').next())
        .any(|line| line.split_whitespace().skip(1).any(|name| name == domain))
}

/// The hosts file of the system.
pub fn hosts_file() -> PathBuf {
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

/// The hosts file, empty when the system has none. One that cannot be read is an error: it would be replaced.
pub fn read_hosts(file: &Path) -> Result<String> {
    match std::fs::read_to_string(file) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        read => read.map_err(|error| Error::Hosts(error.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_a_domain_only_under_its_whole_name() {
        let hosts = "127.0.0.1 my-shop.test blog.test\n# 127.0.0.1 old.test\n";

        assert!(gives(hosts, "my-shop.test"));
        assert!(gives(hosts, "blog.test"));
        assert!(!gives(hosts, "shop.test"));
        assert!(!gives(hosts, "old.test"));
    }

    #[test]
    fn it_never_takes_an_unreadable_hosts_file_for_an_empty_one() {
        let dir = tempfile::TempDir::new().unwrap();
        let file = dir.path().join("hosts");

        assert_eq!(read_hosts(&file).unwrap(), "");
        std::fs::write(&file, b"127.0.0.1 caf\xe9.test\n").unwrap();
        assert!(matches!(read_hosts(&file), Err(Error::Hosts(_))));
        assert!(matches!(read_hosts(dir.path()), Err(Error::Hosts(_))));
    }
}

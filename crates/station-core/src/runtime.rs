use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};

use crate::process::command;

use ureq::tls::{RootCerts, TlsConfig};

use crate::{Error, Result};

/// The release of this repository that holds one FrankenPHP binary per PHP version and system.
const RUNTIMES_URL: &str = "https://github.com/orbelhq/station/releases/download/runtimes-v1";
const COMPOSER_URL: &str = "https://github.com/composer/composer/releases/latest/download/composer.phar";

/// A `php` command for Composer scripts and project tools: FrankenPHP's own PHP CLI. That CLI runs a script or
/// `-r` code but stops on the `-d` options that Composer puts before them in `@php` scripts, so they are dropped.
const PHP_SHIM: &str = r#"#!/bin/sh
dir=$(dirname "$0")
options=1
for arg do
  shift
  if [ -n "$value" ]; then value=; continue; fi
  if [ -n "$options" ]; then
    case $arg in
      -d) value=1; continue ;;
      -d*) continue ;;
      *) options= ;;
    esac
  fi
  set -- "$@" "$arg"
done
exec "$dir/frankenphp" php-cli "$@"
"#;

/// One PHP version's runtime: a static FrankenPHP binary, which is both the server and the PHP CLI,
/// plus Composer, shared by every version.
#[derive(Debug, Clone)]
pub struct Runtime {
    root: PathBuf,
    php: String,
}

impl Runtime {
    /// The runtime of `php` (one of [`PHP`](crate::PHP)'s versions) under the `root` folder of every runtime.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, php: &str) -> Self {
        Self {
            root: root.into(),
            php: php.to_owned(),
        }
    }

    #[must_use]
    pub fn frankenphp(&self) -> PathBuf {
        self.dir().join(executable("frankenphp"))
    }

    /// The folder of the runtime's `php.ini`, for the `PHPRC` variable: the Windows runtime loads its
    /// extensions through it, the static ones ignore it.
    #[must_use]
    pub fn ini_folder(&self) -> PathBuf {
        self.dir()
    }

    #[must_use]
    pub fn is_installed(&self) -> bool {
        [self.frankenphp(), self.php(), self.composer()]
            .iter()
            .all(|file| file.is_file())
    }

    /// Downloads this version's FrankenPHP and Composer when they are missing.
    pub fn install(&self) -> Result<()> {
        if !self.frankenphp().is_file() {
            let asset = asset_name(std::env::consts::OS, std::env::consts::ARCH, &self.php)
                .ok_or(Error::UnsupportedPlatform)?;
            std::fs::create_dir_all(self.dir())?;
            self.download_runtime(&asset)?;
        }

        self.update_php_shim()?;

        if self.composer().is_file() {
            return Ok(());
        }

        download(COMPOSER_URL, &self.composer())
    }

    /// A static binary on Linux and macOS, with a `php` command beside it; a zip that holds `php.exe` on Windows.
    fn download_runtime(&self, asset: &str) -> Result<()> {
        let url = format!("{RUNTIMES_URL}/{asset}");

        if Path::new(asset).extension().is_some_and(|extension| extension == "zip") {
            let archive = self.dir().join(asset);
            download(&url, &archive)?;
            unzip(&archive, &self.dir()).map_err(|error| Error::Download {
                url,
                reason: error.to_string(),
            })?;

            return Ok(std::fs::remove_file(archive)?);
        }

        download(&url, &self.frankenphp())?;

        make_executable(&self.frankenphp())
    }

    /// Writes the `php` command beside a static binary, and replaces one that an earlier version wrote.
    /// The Windows runtime has a real `php.exe`.
    fn update_php_shim(&self) -> Result<()> {
        if cfg!(windows) || std::fs::read_to_string(self.php()).is_ok_and(|shim| shim == PHP_SHIM) {
            return Ok(());
        }

        std::fs::write(self.php(), PHP_SHIM)?;

        make_executable(&self.php())
    }

    /// Runs `composer <args>` in `folder` with the runtime's own PHP and waits for it.
    pub fn composer_run(&self, folder: &Path, args: &[&str]) -> Result<()> {
        let output = command(self.php())
            .arg(self.composer())
            .args(args)
            .arg("--no-interaction")
            .env("PHP_BINARY", self.php())
            .env("PHPRC", self.ini_folder())
            .env("PATH", self.path_with_php())
            .current_dir(folder)
            .output()?;

        if output.status.success() {
            return Ok(());
        }

        Err(Error::Composer {
            command: args.join(" "),
            output: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        })
    }

    fn dir(&self) -> PathBuf {
        self.root.join(format!("{}{}", crate::PHP.name, self.php))
    }

    fn composer(&self) -> PathBuf {
        self.root.join("composer.phar")
    }

    fn php(&self) -> PathBuf {
        self.dir().join(executable("php"))
    }

    /// The system `PATH` with the runtime folder first, so that `php` names the runtime's PHP.
    fn path_with_php(&self) -> OsString {
        let system = std::env::var_os("PATH").unwrap_or_default();
        let folders = std::iter::once(self.dir()).chain(std::env::split_paths(&system));

        std::env::join_paths(folders).unwrap_or(system)
    }
}

/// The release asset of a PHP version for a system, as `std::env::consts` spells it.
#[must_use]
pub fn asset_name(os: &str, arch: &str, php: &str) -> Option<String> {
    let system = match (os, arch) {
        ("linux", "x86_64") => "linux-x86_64",
        ("linux", "aarch64") => "linux-aarch64",
        ("macos", "aarch64") => "mac-arm64",
        ("windows", "x86_64") => return Some(format!("frankenphp-php{php}-windows-x86_64.zip")),
        _ => return None,
    };

    Some(format!("frankenphp-php{php}-{system}"))
}

/// Streams `url` into a temporary file next to `target`, then moves it in place.
///
/// Certificates are checked against the system's store, so a company proxy that the system trusts works too.
fn download(url: &str, target: &Path) -> Result<()> {
    let failed = |reason: String| Error::Download {
        url: url.to_owned(),
        reason,
    };
    let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build();
    let agent: ureq::Agent = ureq::Agent::config_builder().tls_config(tls).build().into();
    let mut response = agent.get(url).call().map_err(|error| failed(error.to_string()))?;
    let partial = target.with_extension("part");
    let mut file = File::create(&partial)?;

    std::io::copy(&mut response.body_mut().as_reader(), &mut file).map_err(|error| failed(error.to_string()))?;
    std::fs::rename(&partial, target)?;

    Ok(())
}

fn executable(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

fn unzip(archive: &Path, folder: &Path) -> zip::result::ZipResult<()> {
    zip::ZipArchive::new(File::open(archive)?)?.extract(folder)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;

    Ok(())
}

// Same signature as on Unix, where setting the mode can fail.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)]
fn make_executable(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_the_release_asset_of_each_supported_system() {
        let asset = |os, arch| asset_name(os, arch, "8.3");

        assert_eq!(
            asset("macos", "aarch64").as_deref(),
            Some("frankenphp-php8.3-mac-arm64")
        );
        assert_eq!(
            asset("linux", "x86_64").as_deref(),
            Some("frankenphp-php8.3-linux-x86_64")
        );
        assert_eq!(
            asset("windows", "x86_64").as_deref(),
            Some("frankenphp-php8.3-windows-x86_64.zip")
        );
        assert_eq!(asset("windows", "aarch64"), None);
        assert_eq!(asset("macos", "x86_64"), None);
    }

    #[cfg(unix)]
    #[test]
    fn its_php_command_drops_the_options_that_composer_gives_before_the_code() {
        let root = tempfile::TempDir::new().unwrap();
        let runtime = Runtime::new(root.path(), "8.4");
        std::fs::create_dir_all(runtime.dir()).unwrap();
        // A FrankenPHP that prints the arguments it receives, one per line.
        std::fs::write(runtime.frankenphp(), "#!/bin/sh\nprintf '%s\\n' \"$@\"\n").unwrap();
        make_executable(&runtime.frankenphp()).unwrap();
        std::fs::write(runtime.php(), "an earlier shim").unwrap();

        runtime.update_php_shim().unwrap();
        let output = command(runtime.php())
            .args([
                "-d",
                "memory_limit=1G",
                "-dallow_url_fopen=1",
                "-r",
                "echo 1;",
                "-d",
                "kept",
            ])
            .output()
            .unwrap();

        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "php-cli\n-r\necho 1;\n-d\nkept\n"
        );
    }
}

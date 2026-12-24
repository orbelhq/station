use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use ureq::tls::{RootCerts, TlsConfig};

use crate::{Error, Result};

/// Never set: the flag of a download that nobody can cancel.
static NEVER: AtomicBool = AtomicBool::new(false);

/// What a download tells the app, and how the app stops it.
pub struct Progress<'a> {
    /// Called after each chunk with the bytes received so far and the total size, when the server gives it.
    pub on_bytes: &'a (dyn Fn(u64, Option<u64>) + Sync),
    /// Set by the app to stop the download; it then fails with [`Error::Cancelled`].
    pub cancel: &'a AtomicBool,
}

impl Progress<'_> {
    /// A download that reports nothing and runs to its end.
    #[must_use]
    pub fn none() -> Progress<'static> {
        Progress {
            on_bytes: &|_, _| {},
            cancel: &NEVER,
        }
    }
}

impl std::fmt::Debug for Progress<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Progress").finish_non_exhaustive()
    }
}

/// Streams `url` into a temporary file next to `target`, then moves it in place.
///
/// Certificates are checked against the system's store, so a company proxy that the system trusts works too.
pub fn download(url: &str, target: &Path, progress: &Progress) -> Result<()> {
    let failed = |reason: String| Error::Download {
        url: url.to_owned(),
        reason,
    };
    let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build();
    let agent: ureq::Agent = ureq::Agent::config_builder().tls_config(tls).build().into();
    let mut response = agent.get(url).call().map_err(|error| failed(error.to_string()))?;
    let total = response.body().content_length();
    let partial = partial(target);
    let copied = copy(&mut response.body_mut().as_reader(), &partial, total, progress);

    match copied {
        Ok(()) => Ok(std::fs::rename(&partial, target)?),
        Err(error) => {
            // A partial file would read as installed once renamed: it goes, whatever stopped the download.
            let _ = std::fs::remove_file(&partial);

            Err(match error {
                Error::Io(io) => failed(io.to_string()),
                other => other,
            })
        }
    }
}

/// The file of one download: two PHP versions that install at once both download Composer, never into the same one.
fn partial(target: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);

    target.with_extension(format!("part{}", NEXT.fetch_add(1, Ordering::Relaxed)))
}

/// Copies `reader` into `path` chunk by chunk, reporting each chunk and stopping when the app cancels.
pub fn copy(reader: &mut impl Read, path: &Path, total: Option<u64>, progress: &Progress) -> Result<()> {
    let mut file = File::create(path)?;
    let mut buffer = vec![0; 64 * 1024];
    let mut received = 0;

    loop {
        if progress.cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }

        let read = reader.read(&mut buffer)?;

        if read == 0 {
            return Ok(());
        }

        file.write_all(&buffer[..read])?;
        received += read as u64;
        (progress.on_bytes)(received, total);
    }
}

pub fn unzip(archive: &Path, folder: &Path) -> zip::result::ZipResult<()> {
    zip::ZipArchive::new(File::open(archive)?)?.extract(folder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn it_gives_each_download_its_own_partial_file() {
        let target = Path::new("/runtimes/composer.phar");

        assert_ne!(partial(target), partial(target));
        assert_eq!(partial(target).parent(), target.parent());
    }

    #[test]
    fn it_unpacks_an_archive_only_inside_its_folder() {
        let dir = tempfile::TempDir::new().unwrap();
        let (archive, folder) = (dir.path().join("runtime.zip"), dir.path().join("php8.4"));
        let pack = |name: &str| {
            let mut writer = zip::ZipWriter::new(File::create(&archive).unwrap());
            writer
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"content").unwrap();
            writer.finish().unwrap();
        };

        pack("ext/php_intl.dll");
        unzip(&archive, &folder).unwrap();
        pack("../outside.dll");
        // Refused or kept inside: either way, nothing lands beside the folder.
        let _ = unzip(&archive, &folder);

        assert_eq!(std::fs::read(folder.join("ext/php_intl.dll")).unwrap(), b"content");
        assert!(!dir.path().join("outside.dll").exists());
    }

    #[test]
    fn it_reports_each_chunk_and_stops_when_cancelled() {
        let dir = tempfile::TempDir::new().unwrap();
        let target = dir.path().join("file");
        let seen = Mutex::new(Vec::new());
        let cancel = AtomicBool::new(false);
        let on_bytes = |received, total| seen.lock().unwrap().push((received, total));
        let progress = Progress {
            on_bytes: &on_bytes,
            cancel: &cancel,
        };

        copy(&mut [7_u8; 100].as_slice(), &target, Some(100), &progress).unwrap();
        cancel.store(true, Ordering::Relaxed);
        let cancelled = copy(&mut [7_u8; 100].as_slice(), &target, Some(100), &progress);

        assert_eq!(*seen.lock().unwrap(), [(100, Some(100))]);
        assert!(matches!(cancelled, Err(Error::Cancelled)));
    }
}

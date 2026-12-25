//! Composer, run with the PHP of a runtime.

use std::ffi::OsString;
use std::path::Path;

use crate::process::{command, run};
use crate::setup::created;
use crate::{Result, Runtime};

impl Runtime {
    /// Creates the project `name` in `folder` from `orbel/php`, with its dependencies: its scripts need them.
    pub fn create_project(&self, folder: &Path, name: &str) -> Result<()> {
        created(folder, name, || {
            self.composer_run(folder, &["create-project", "orbel/php", name])
        })
    }

    /// Runs `composer <args>` in `folder` with the runtime's own PHP and waits for it.
    pub fn composer_run(&self, folder: &Path, args: &[&str]) -> Result<()> {
        let mut composer = command(self.php());
        composer
            .arg(self.composer())
            .args(args)
            .arg("--no-interaction")
            .env("PHP_BINARY", self.php())
            .env("PHPRC", self.ini_folder())
            .env("PATH", self.path_with_php())
            .current_dir(folder);

        run(&mut composer, &format!("composer {}", args.join(" ")))
    }

    /// The system `PATH` with the runtime folder first, so that `php` names the runtime's PHP.
    fn path_with_php(&self) -> OsString {
        let system = std::env::var_os("PATH").unwrap_or_default();
        let folders = std::iter::once(self.dir()).chain(std::env::split_paths(&system));

        std::env::join_paths(folders).unwrap_or(system)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::runtime::make_executable;

    #[test]
    fn it_leaves_no_folder_behind_a_creation_that_fails() {
        let root = tempfile::TempDir::new().unwrap();
        let runtime = Runtime::new(root.path().join("runtimes"), "8.4");
        let folder = root.path().join("projects");
        std::fs::create_dir_all(runtime.dir()).unwrap();
        std::fs::create_dir_all(folder.join("mine")).unwrap();
        // A Composer that writes a file in the folder of the project, its last argument but one, then fails.
        std::fs::write(
            runtime.php(),
            "#!/bin/sh\nmkdir -p \"$4\" && touch \"$4/file\"\nexit 1\n",
        )
        .unwrap();
        make_executable(&runtime.php()).unwrap();

        assert!(runtime.create_project(&folder, "shop").is_err());
        assert!(runtime.create_project(&folder, "mine").is_err());

        assert!(!folder.join("shop").exists());
        assert!(folder.join("mine/file").exists());
    }
}

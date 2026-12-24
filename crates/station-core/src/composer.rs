//! Composer, run with the PHP of a runtime.

use std::ffi::OsString;
use std::path::Path;

use crate::process::command;
use crate::{Error, Result, Runtime};

impl Runtime {
    /// Creates the project `name` in `folder` from `orbel/php`, with its dependencies: the skeleton's scripts need them.
    /// A creation that fails leaves no folder behind, so that it can start again.
    pub fn create_project(&self, folder: &Path, name: &str) -> Result<()> {
        std::fs::create_dir_all(folder)?;
        let project = folder.join(name);
        let existed = project.exists();
        let created = self.composer_run(folder, &["create-project", "orbel/php", name]);

        if created.is_err() && !existed && project.exists() {
            std::fs::remove_dir_all(project)?;
        }

        created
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

//! What a project needs before its server starts: its files, then its dependencies. This work is slow, so it happens
//! outside [`Station`](crate::Station).

use std::path::Path;

use crate::process::{command, run};
use crate::tools::{path_variable, require};
use crate::{Cli, Language, Progress, Project, Result, Runtime};

/// Installs what the app gives to run projects in `language`, or checks the tools that the computer must have.
pub fn prepare(runtimes: &Path, language: &Language, version: &str, progress: &Progress) -> Result<()> {
    if language.has_runtime() {
        return Runtime::new(runtimes, version).install_with(progress);
    }

    // The others only create projects.
    language.tools.first().map_or(Ok(()), |tool| require(tool))?;

    Cli::new(runtimes).install()
}

/// Creates the project `name` in `folder` from the skeleton of `language`, once [`prepare`] is done.
pub fn create_project(runtimes: &Path, language: &Language, version: &str, folder: &Path, name: &str) -> Result<()> {
    if language.has_runtime() {
        return Runtime::new(runtimes, version).create_project(folder, name);
    }

    language.tools.iter().try_for_each(|tool| require(tool))?;

    Cli::new(runtimes).create_project(folder, name, language)
}

/// Installs the dependencies of a project that [lacks them](Project::lacks_dependencies), once [`prepare`] is done.
pub fn install_dependencies(runtimes: &Path, project: &Project) -> Result<()> {
    let language = project.language();
    let install = language.dependencies.as_ref().map(|dependencies| dependencies.install);
    let Some((program, args)) = install.and_then(<[_]>::split_first) else {
        return Ok(());
    };

    if language.has_runtime() {
        return Runtime::new(runtimes, &project.version).composer_run(&project.path, args);
    }

    let mut install = command(program);
    install
        .args(args)
        .current_dir(&project.path)
        .env("PATH", path_variable()?);

    run(&mut install, &format!("{program} {}", args.join(" ")))
}

/// Runs `create`, which writes the project `name` in `folder`. A creation that fails leaves no folder behind, so that
/// it can start again.
pub(crate) fn created(folder: &Path, name: &str, create: impl FnOnce() -> Result<()>) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let project = folder.join(name);
    let existed = project.exists();
    let created = create();

    if created.is_err() && !existed && project.exists() {
        std::fs::remove_dir_all(project)?;
    }

    created
}

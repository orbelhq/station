use std::path::PathBuf;

/// Everything that can go wrong in Orbel Station, written for the person who reads it in the app.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Io(#[from] std::io::Error),

    #[error("the settings file is not valid JSON: {0}")]
    Settings(#[from] serde_json::Error),

    #[error("the download of {url} failed: {reason}")]
    Download { url: String, reason: String },

    #[error("{} is not an Orbel project: no manifest in it names the Orbel framework", .0.display())]
    NotAnOrbelProject(PathBuf),

    #[error("no project is named {0}")]
    UnknownProject(String),

    #[error("{language} {version} is not available: choose {available}")]
    UnsupportedVersion {
        language: &'static str,
        version: String,
        available: String,
    },

    #[error("{0} has no compose.yaml: run orbel capsule:install in the project first")]
    NoCompose(String),

    #[error("Docker is not installed: install it to run this project with Capsule")]
    NoDocker,

    #[error("the local certificate authority could not be created: {0}")]
    Certificate(String),

    #[error("the hosts file could not be read, so it stays as it is: {0}")]
    Hosts(String),

    #[error("the administrator step did not finish: {0}")]
    Admin(String),

    #[error("Orbel Station does not run on this system yet")]
    UnsupportedPlatform,

    #[error("the download was cancelled")]
    Cancelled,

    #[error("{language} {version} runs {projects}: stop it first")]
    RuntimeInUse {
        language: &'static str,
        version: String,
        projects: String,
    },

    #[error("{0} could not be opened")]
    Open(String),

    #[error("composer {command} failed: {output}")]
    Composer { command: String, output: String },
}

pub type Result<T> = std::result::Result<T, Error>;

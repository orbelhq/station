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

    #[error("{} is not an Orbel project: its composer.json does not require orbel/framework", .0.display())]
    NotAnOrbelProject(PathBuf),

    #[error("no project is named {0}")]
    UnknownProject(String),

    #[error("PHP {0} is not available: choose 8.2, 8.3, 8.4 or 8.5")]
    UnsupportedPhp(String),

    #[error("{0} has no compose.yaml: run ./orbel capsule:install in the project first")]
    NoCompose(String),

    #[error("Docker is not installed: install it to run this project with Capsule")]
    NoDocker,

    #[error("the local certificate authority could not be created: {0}")]
    Certificate(String),

    #[error("the administrator step did not finish: {0}")]
    Admin(String),

    #[error("Orbel Station does not run on this system yet")]
    UnsupportedPlatform,

    #[error("composer {command} failed: {output}")]
    Composer { command: String, output: String },
}

pub type Result<T> = std::result::Result<T, Error>;

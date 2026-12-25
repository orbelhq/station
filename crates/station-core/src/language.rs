//! The languages Orbel projects are written in. Supporting a new language is one entry in [`LANGUAGES`], added when the
//! `orbel` command creates and serves its projects.

use std::path::Path;

use serde::Serialize;

/// A language as the app knows it: how to recognize its projects and what runs them.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Language {
    /// The name saved in `projects.json` and used in folder names, such as `runtimes/php8.4`.
    pub name: &'static str,
    /// The name shown in the app.
    pub label: &'static str,
    /// The file, at the root of a project, that lists its dependencies.
    pub manifest: &'static str,
    /// The Orbel framework package that the manifest names in an Orbel project.
    pub framework: &'static str,
    /// The versions of the app that a project can run on, oldest first. None when the project runs on what the computer
    /// has: the project itself then names the version that it needs.
    pub versions: &'static [&'static str],
    /// The version given to a new project, empty without `versions`.
    pub default_version: &'static str,
    /// The commands of the [tools](crate::TOOLS) that the computer must have: the one that runs its projects, then
    /// those that create them. None when the app installs what it needs.
    pub tools: &'static [&'static str],
    /// The dependencies of a project, when they install in a step of their own.
    pub dependencies: Option<Dependencies>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Dependencies {
    /// The file or folder that a project holds once they are installed.
    pub installed: &'static str,
    /// The command that installs them; Composer is the one of the app.
    pub install: &'static [&'static str],
}

/// npm is a batch file on Windows.
const NPM: &str = if cfg!(windows) { "npm.cmd" } else { "npm" };

pub const PHP: Language = Language {
    name: "php",
    label: "PHP",
    manifest: "composer.json",
    framework: "\"orbel/framework\"",
    versions: &["8.4", "8.5"],
    default_version: "8.4",
    tools: &[],
    dependencies: Some(Dependencies {
        installed: "vendor/autoload.php",
        install: &["composer", "install"],
    }),
};

pub const LANGUAGES: &[Language] = &[
    PHP,
    Language {
        name: "go",
        label: "Go",
        manifest: "go.mod",
        framework: "github.com/orbelhq/go-framework",
        versions: &[],
        default_version: "",
        tools: &["go", "git"],
        dependencies: None,
    },
    Language {
        name: "node",
        label: "Node.js",
        manifest: "package.json",
        framework: "\"@orbel/framework\"",
        versions: &[],
        default_version: "",
        tools: &["node", "git"],
        dependencies: Some(Dependencies {
            installed: "node_modules",
            install: &[NPM, "install"],
        }),
    },
    Language {
        name: "rust",
        label: "Rust",
        manifest: "Cargo.toml",
        framework: "orbel-console",
        versions: &[],
        default_version: "",
        tools: &["cargo", "git"],
        dependencies: None,
    },
    Language {
        name: "kotlin",
        label: "Kotlin",
        manifest: "build.gradle.kts",
        framework: "com.orbelhq.orbel",
        versions: &[],
        default_version: "",
        tools: &["java", "git"],
        dependencies: None,
    },
];

impl Language {
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        LANGUAGES.iter().find(|language| language.name == name)
    }

    /// The language of the Orbel project in `folder`: its manifest names the Orbel framework.
    #[must_use]
    pub fn of(folder: &Path) -> Option<&'static Self> {
        LANGUAGES.iter().find(|language| {
            std::fs::read_to_string(folder.join(language.manifest))
                .is_ok_and(|manifest| manifest.contains(language.framework))
        })
    }

    /// Whether the app runs its projects with a runtime that it installs, and not with the tools of the computer.
    #[must_use]
    pub fn has_runtime(&self) -> bool {
        self.tools.is_empty()
    }

    #[must_use]
    pub fn supports(&self, version: &str) -> bool {
        self.versions.contains(&version)
    }

    /// `version`, or the default one when the app no longer offers it.
    #[must_use]
    pub fn offered<'a>(&self, version: &'a str) -> &'a str {
        if self.supports(version) {
            version
        } else {
            self.default_version
        }
    }
}

//! The languages Orbel projects are written in. Supporting a new language is one entry in [`LANGUAGES`],
//! plus its runtime and server, added when its skeleton is published.

use std::path::Path;

use serde::Serialize;

/// A language as the app knows it: how to recognize its projects and which versions can run them.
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
    /// The versions a project can run on, oldest first.
    pub versions: &'static [&'static str],
    /// The version given to a new project.
    pub default_version: &'static str,
}

pub const PHP: Language = Language {
    name: "php",
    label: "PHP",
    manifest: "composer.json",
    framework: "\"orbel/framework\"",
    versions: &["8.4", "8.5"],
    default_version: "8.4",
};

pub const LANGUAGES: &[Language] = &[PHP];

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

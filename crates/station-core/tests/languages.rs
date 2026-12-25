use std::path::Path;

use station_core::{Language, LANGUAGES, TOOLS};
use tempfile::TempDir;

/// What each skeleton writes in its manifest.
const MANIFESTS: [(&str, &str, &str); 5] = [
    ("php", "composer.json", r#"{"require": {"orbel/framework": "^3.7"}}"#),
    (
        "go",
        "go.mod",
        "module app\n\nrequire github.com/orbelhq/go-framework/v2 v2.9.1\n",
    ),
    (
        "node",
        "package.json",
        r#"{"dependencies": {"@orbel/framework": "1.7.2"}}"#,
    ),
    ("rust", "Cargo.toml", "[dependencies]\norbel-console = \"=1.5.2\"\n"),
    (
        "kotlin",
        "build.gradle.kts",
        "plugins { id(\"com.orbelhq.orbel\") version \"0.1.0-alpha.9\" }\n",
    ),
];

fn language_of(folder: &Path) -> Option<&'static str> {
    Language::of(folder).map(|language| language.name)
}

#[test]
fn it_recognizes_a_project_of_each_language() {
    for (name, manifest, content) in MANIFESTS {
        let folder = TempDir::new().unwrap();

        std::fs::write(folder.path().join(manifest), "another project").unwrap();
        assert_eq!(language_of(folder.path()), None);

        std::fs::write(folder.path().join(manifest), content).unwrap();
        assert_eq!(language_of(folder.path()), Some(name));
    }

    assert_eq!(MANIFESTS.len(), LANGUAGES.len());
}

#[test]
fn a_language_runs_on_a_runtime_of_the_app_or_on_tools_that_it_looks_for() {
    for language in LANGUAGES {
        let known = |command: &&str| TOOLS.iter().any(|tool| tool.command == *command);

        assert_eq!(
            language.has_runtime(),
            !language.versions.is_empty(),
            "{}",
            language.name
        );
        assert!(language.tools.iter().all(known), "{}", language.name);
    }
}

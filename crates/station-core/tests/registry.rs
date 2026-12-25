use std::path::{Path, PathBuf};

use station_core::{Engine, Error, Registry};
use tempfile::TempDir;

fn orbel_project(root: &Path, name: &str) -> PathBuf {
    let path = root.join(name);
    let manifest = r#"{"require": {"orbel/framework": "^0.2"}}"#;

    std::fs::create_dir_all(&path)
        .and_then(|()| std::fs::write(path.join("composer.json"), manifest))
        .map_or_else(|error| unreachable!("the test folder is writable: {error}"), |()| path)
}

#[test]
fn it_gives_each_new_project_the_next_port() {
    let dir = TempDir::new().unwrap();
    let mut registry = Registry::load(dir.path().join("projects.json")).unwrap();

    let shop = registry.add(&orbel_project(dir.path(), "shop")).unwrap();
    let blog = registry.add(&orbel_project(dir.path(), "blog")).unwrap();

    assert_eq!((shop.name.as_str(), shop.port), ("shop", 8000));
    assert_eq!((blog.name.as_str(), blog.port), ("blog", 8001));
    assert_eq!(shop.url(), "http://localhost:8000");
}

#[test]
fn it_returns_a_known_folder_unchanged() {
    let dir = TempDir::new().unwrap();
    let mut registry = Registry::load(dir.path().join("projects.json")).unwrap();
    let path = orbel_project(dir.path(), "shop");

    let first = registry.add(&path).unwrap();
    let again = registry.add(&path).unwrap();

    assert_eq!(first, again);
    assert_eq!(registry.projects().len(), 1);
}

#[test]
fn it_keeps_names_unique() {
    let dir = TempDir::new().unwrap();
    let mut registry = Registry::load(dir.path().join("projects.json")).unwrap();

    registry.add(&orbel_project(&dir.path().join("a"), "api")).unwrap();
    let second = registry.add(&orbel_project(&dir.path().join("b"), "api")).unwrap();

    assert_eq!(second.name, "api-2");
}

#[test]
fn it_gives_no_two_projects_the_same_domain() {
    let dir = TempDir::new().unwrap();
    let mut registry = Registry::load(dir.path().join("projects.json")).unwrap();

    registry.add(&orbel_project(dir.path(), "my_app")).unwrap();
    let second = registry.add(&orbel_project(dir.path(), "my-app")).unwrap();

    assert_eq!(second.domain(), "my-app-2.test");
}

#[test]
fn it_refuses_a_folder_that_is_not_an_orbel_project() {
    let dir = TempDir::new().unwrap();
    let mut registry = Registry::load(dir.path().join("projects.json")).unwrap();
    std::fs::write(dir.path().join("composer.json"), r#"{"require": {"php": ">=8.2"}}"#).unwrap();

    let result = registry.add(dir.path());

    assert!(matches!(result, Err(Error::NotAnOrbelProject(_))));
}

#[test]
fn it_saves_the_projects_between_runs() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("settings").join("projects.json");
    let mut registry = Registry::load(&file).unwrap();
    registry.add(&orbel_project(dir.path(), "shop")).unwrap();
    registry.add(&orbel_project(dir.path(), "blog")).unwrap();
    registry.remove("blog").unwrap();
    assert!(!file.with_extension("next").exists());

    let reloaded = Registry::load(&file).unwrap();

    assert_eq!(reloaded.projects().len(), 1);
    assert_eq!(reloaded.find("shop").unwrap().port, 8000);
    assert!(matches!(reloaded.find("blog"), Err(Error::UnknownProject(_))));
}

#[test]
fn it_changes_the_version_of_a_project() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("projects.json");
    let mut registry = Registry::load(&file).unwrap();
    let shop = registry.add(&orbel_project(dir.path(), "shop")).unwrap();

    registry.set_version("shop", "8.5").unwrap();
    let refused = registry.set_version("shop", "7.4");

    assert_eq!((shop.language.as_str(), shop.version.as_str()), ("php", "8.4"));
    assert_eq!(Registry::load(&file).unwrap().find("shop").unwrap().version, "8.5");
    assert!(matches!(refused, Err(Error::UnsupportedVersion { .. })));
}

#[test]
fn it_reads_a_projects_file_written_before_php_versions() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("projects.json");
    std::fs::write(&file, r#"[{"name": "shop", "path": "/srv/shop", "port": 8000}]"#).unwrap();

    let registry = Registry::load(&file).unwrap();

    let shop = registry.find("shop").unwrap();

    assert_eq!(
        (shop.language.as_str(), shop.version.as_str(), shop.engine),
        ("php", "8.4", Engine::Native)
    );
}

#[test]
fn it_runs_a_project_in_capsule_only_with_a_compose_file() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("projects.json");
    let mut registry = Registry::load(&file).unwrap();
    let path = orbel_project(dir.path(), "shop");
    registry.add(&path).unwrap();

    let refused = registry.set_engine("shop", Engine::Capsule);
    std::fs::write(path.join("compose.yaml"), "services: {}\n").unwrap();
    registry.set_engine("shop", Engine::Capsule).unwrap();

    assert!(matches!(refused, Err(Error::NoCompose(_))));
    assert_eq!(
        Registry::load(&file).unwrap().find("shop").unwrap().engine,
        Engine::Capsule
    );
}

#[test]
fn it_reads_the_php_version_saved_before_other_languages() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("projects.json");
    std::fs::write(
        &file,
        r#"[{"name": "shop", "path": "/srv/shop", "port": 8000, "php": "8.5"}]"#,
    )
    .unwrap();

    let registry = Registry::load(&file).unwrap();
    let shop = registry.find("shop").unwrap();

    assert_eq!((shop.language().name, shop.version.as_str()), ("php", "8.5"));
}

#[test]
fn it_remembers_when_a_project_last_started() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("projects.json");
    let mut registry = Registry::load(&file).unwrap();
    registry.add(&orbel_project(dir.path(), "shop")).unwrap();

    registry.set_last_started("shop", 1_797_000_000_000).unwrap();

    let shop = Registry::load(&file).unwrap().find("shop").unwrap().clone();
    assert_eq!(shop.last_started, Some(1_797_000_000_000));
}

#[test]
fn it_moves_a_project_off_a_php_version_that_the_app_no_longer_offers() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("projects.json");
    let project = |name: &str, language: &str, version: &str| {
        format!(
            r#"{{"name": "{name}", "path": "/srv", "port": 8000, "language": "{language}", "version": "{version}"}}"#
        )
    };
    let projects = [
        project("old", "php", "8.2"),
        project("older-app", "php", "8.3"),
        project("current", "php", "8.5"),
        project("later-app", "swift", "6.4"),
    ];
    std::fs::write(&file, format!("[{}]", projects.join(","))).unwrap();

    let registry = Registry::load(&file).unwrap();

    let versions: Vec<&str> = registry
        .projects()
        .iter()
        .map(|project| project.version.as_str())
        .collect();
    assert_eq!(versions, ["8.4", "8.4", "8.5", "6.4"]);
}

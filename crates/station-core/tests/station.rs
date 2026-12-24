use std::path::Path;

use station_core::{Error, Home, Settings, Station, PHP};
use tempfile::TempDir;

/// Writes an empty file, creating its folder; the test folder is always writable.
fn touch(path: &Path) {
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, ""));

    written.unwrap_or_else(|error| unreachable!("the test folder is writable: {error}"));
}

/// The files of an installed runtime, empty: enough for the app to count it as installed.
fn install(home: &Home, version: &str) {
    for name in ["frankenphp", "php"] {
        let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
        touch(&home.runtimes().join(format!("php{version}")).join(file));
    }

    touch(&home.runtimes().join("composer.phar"));
}

fn orbel_project(root: &Path, name: &str) -> std::path::PathBuf {
    let path = root.join(name);
    let manifest = r#"{"require": {"orbel/framework": "^0.2"}}"#;

    std::fs::create_dir_all(&path)
        .and_then(|()| std::fs::write(path.join("composer.json"), manifest))
        .map_or_else(|error| unreachable!("the test folder is writable: {error}"), |()| path)
}

#[test]
fn it_lists_every_php_version_newest_first_with_its_projects() {
    let dir = TempDir::new().unwrap();
    let home = Home::new(dir.path().join("home"));
    install(&home, PHP.default_version);
    let mut station = Station::open(&home).unwrap();
    station.add(&orbel_project(dir.path(), "shop")).unwrap();

    let runtimes = station.runtimes();
    let default = runtimes
        .iter()
        .find(|runtime| runtime.version == PHP.default_version)
        .unwrap();

    assert_eq!(runtimes.len(), PHP.versions.len());
    assert_eq!(
        runtimes.first().map(|runtime| runtime.version.as_str()),
        PHP.versions.last().copied()
    );
    assert!(default.installed);
    assert_eq!(default.projects, 1);
    assert_eq!(runtimes.iter().filter(|runtime| runtime.installed).count(), 1);
}

#[test]
fn it_removes_a_runtime_that_nothing_runs_on() {
    let dir = TempDir::new().unwrap();
    let home = Home::new(dir.path());
    install(&home, "8.5");
    let mut station = Station::open(&home).unwrap();

    station.remove_runtime("8.5").unwrap();
    station.remove_runtime("8.5").unwrap();

    assert!(station.runtimes().iter().all(|runtime| !runtime.installed));
}

#[test]
fn it_saves_the_settings_and_refuses_an_unknown_version() {
    let dir = TempDir::new().unwrap();
    let home = Home::new(dir.path());
    let mut station = Station::open(&home).unwrap();
    let chosen = Settings {
        version: "8.5".to_owned(),
        projects_folder: dir.path().join("Codes"),
        menu_bar: false,
    };

    station.set_settings(chosen.clone()).unwrap();
    let refused = station.set_settings(Settings {
        version: "7.4".to_owned(),
        ..chosen.clone()
    });

    assert_eq!(Station::open(&home).unwrap().settings(), &chosen);
    assert!(matches!(refused, Err(Error::UnsupportedVersion { .. })));
    assert_eq!(station.settings(), &chosen);
}

#[test]
fn it_leaves_the_php_versions_that_it_no_longer_offers() {
    let dir = TempDir::new().unwrap();
    let home = Home::new(dir.path());
    install(&home, "8.2");
    install(&home, "8.4");
    std::fs::write(home.settings_file(), r#"{"version": "8.2"}"#).unwrap();

    let station = Station::open(&home).unwrap();

    assert_eq!(station.settings().version, "8.4");
    assert!(!home.runtimes().join("php8.2").exists());
    assert!(home.runtimes().join("php8.4").exists());
}

#[test]
fn it_turns_off_the_domains_whose_authority_could_sign_for_any_domain() {
    let dir = TempDir::new().unwrap();
    let home = Home::new(dir.path());
    let files = ["Caddyfile", "authority.crt", "authority.key", "data/issued.key"];
    for file in files {
        touch(&home.domains().join(file));
    }

    let station = Station::open(&home).unwrap();

    assert!(!station.domains_enabled());
    assert!(files.iter().all(|file| !home.domains().join(file).exists()));
}

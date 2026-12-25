//! The life of a server that starts another process, as `go run` does.
#![cfg(unix)]

use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::{Duration, Instant};

use station_core::{Cli, Engine, Home, Project, Station, Status};
use tempfile::TempDir;

/// A port that nothing listens on.
fn free_port() -> u16 {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .and_then(|listener| listener.local_addr())
        .map_or_else(
            |error| unreachable!("the system gives a port: {error}"),
            |address| address.port(),
        )
}

/// A station with the Go project `shop` on `port`, whose `orbel` command is `script`.
fn station(home: &Home, port: u16, script: &str) -> Station {
    let cli = Cli::new(&home.runtimes());
    let folder = home.runtimes().join("shop");
    let project =
        serde_json::json!([{ "name": "shop", "path": folder, "port": port, "language": "go", "version": "" }]);

    std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::write(cli.program(), script))
        .and_then(|()| std::fs::set_permissions(cli.program(), std::fs::Permissions::from_mode(0o755)))
        .and_then(|()| std::fs::write(home.projects_file(), project.to_string()))
        .unwrap_or_else(|error| unreachable!("the test folder is writable: {error}"));

    Station::open(home).unwrap_or_else(|error| unreachable!("the test folder is readable: {error}"))
}

fn status(station: &mut Station) -> Option<Status> {
    station.projects().first().map(|project| project.status)
}

/// Waits for `value` to hold something, for ten seconds at most.
fn wait<T>(mut value: impl FnMut() -> Option<T>) -> Option<T> {
    let start = Instant::now();

    while start.elapsed() < Duration::from_secs(10) {
        if let Some(value) = value() {
            return Some(value);
        }

        std::thread::sleep(Duration::from_millis(20));
    }

    None
}

fn is_alive(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn a_project_starts_until_it_answers_and_stops_with_all_its_processes() {
    let dir = TempDir::new().unwrap();
    let port = free_port();
    let script = "#!/bin/sh\nsleep 300 &\necho \"$1 $HOST:$PORT $APP_ENV\"\necho $!\nwait\n";
    let mut station = station(&Home::new(dir.path()), port, script);

    station.start("shop").unwrap();
    let lines = wait(|| Some(station.logs("shop")).filter(|lines| lines.len() == 2)).unwrap();
    let child = lines[1].message.clone();

    assert_eq!(lines[0].message, format!("serve 127.0.0.1:{port} local"));
    assert_eq!(status(&mut station), Some(Status::Starting));
    assert!(station.is_starting("shop").unwrap());

    let _api = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    assert_eq!(status(&mut station), Some(Status::Running));
    assert!(is_alive(&child));

    station.stop("shop");
    assert_eq!(status(&mut station), Some(Status::Stopped));
    assert_eq!(wait(|| (!is_alive(&child)).then_some(())), Some(()));
}

#[test]
fn a_project_does_not_start_on_a_port_that_another_program_holds() {
    let dir = TempDir::new().unwrap();
    let other = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = other.local_addr().unwrap().port();
    let mut station = station(&Home::new(dir.path()), port, "#!/bin/sh\necho started\nsleep 300\n");

    station.start("shop").unwrap();
    let project = station.projects().remove(0);
    assert_eq!(project.status, Status::Failed);
    assert_eq!(project.failure.as_deref(), Some("Port in use"));
    let expected = format!("Another program uses port {port}: stop it, then start the project.");
    assert_eq!(station.logs("shop")[0].message, expected);

    drop(other);
    // A process that another test starts at this moment may hold a copy of the listener for an instant.
    let starts = |station: &mut Station| {
        station.start("shop").unwrap();
        status(station).filter(|status| *status == Status::Starting)
    };
    assert!(wait(|| starts(&mut station)).is_some());
}

#[test]
fn a_port_taken_while_a_project_is_built_is_the_reason_of_its_failure() {
    let dir = TempDir::new().unwrap();
    let script = "#!/bin/sh\necho 'listen tcp: Address already in use' >&2\necho 'exit status 1' >&2\nexit 1\n";
    let mut station = station(&Home::new(dir.path()), free_port(), script);

    station.start("shop").unwrap();
    // The last lines may come after the end of the process.
    let failed = |station: &mut Station| {
        let project = station.projects().remove(0);
        project.failure.filter(|reason| reason == "Port in use")
    };

    assert!(wait(|| failed(&mut station)).is_some());
}

#[test]
fn node_dependencies_are_installed_before_a_start_outside_docker() {
    let dir = TempDir::new().unwrap();
    let mut project = Project {
        name: "shop".to_owned(),
        path: dir.path().to_path_buf(),
        port: 8000,
        language: "node".to_owned(),
        version: String::new(),
        engine: Engine::Native,
        last_started: None,
    };
    assert!(project.lacks_dependencies());

    project.engine = Engine::Capsule;
    assert!(!project.lacks_dependencies());

    project.engine = Engine::Native;
    std::fs::create_dir(dir.path().join("node_modules")).unwrap();
    assert!(!project.lacks_dependencies());
}

#[test]
fn a_server_gets_the_time_to_finish_and_one_signal_only() {
    let dir = TempDir::new().unwrap();
    let ends = dir.path().join("ends");
    let script = format!(
        "#!/bin/sh\ntrap 'echo asked >> {0}; sleep 0.3; echo done >> {0}; exit 0' TERM\necho ready\nwhile :; do sleep 0.05; done\n",
        ends.display()
    );
    let mut station = station(&Home::new(dir.path()), free_port(), &script);

    station.start("shop").unwrap();
    wait(|| (!station.logs("shop").is_empty()).then_some(())).unwrap();
    station.stop_all();

    assert_eq!(std::fs::read_to_string(ends).unwrap(), "asked\ndone\n");
}

use std::path::PathBuf;

use station_core::{hosts, Domains, Engine, Project};

fn project(name: &str, port: u16) -> Project {
    Project {
        name: name.to_owned(),
        path: PathBuf::from("/srv").join(name),
        port,
        language: "php".to_owned(),
        version: "8.4".to_owned(),
        engine: Engine::Native,
        last_started: None,
    }
}

#[test]
fn it_names_the_domain_after_the_project() {
    assert_eq!(project("shop", 8000).domain(), "shop.test");
    assert_eq!(project("My API_2", 8000).domain(), "my-api-2.test");
    assert_eq!(project("__", 8000).domain(), "project.test");
}

#[test]
fn it_replaces_only_its_own_block_in_the_hosts_file() {
    let current =
        "127.0.0.1 localhost\n# Orbel Station: begin\n127.0.0.1 old.test\n# Orbel Station: end\n10.0.0.1 nas\n";

    let updated = hosts(current, &[project("shop", 8000)]);

    assert_eq!(
        updated,
        "127.0.0.1 localhost\n10.0.0.1 nas\n# Orbel Station: begin\n127.0.0.1 shop.test\n::1 shop.test\n# Orbel Station: end\n"
    );
    assert_eq!(hosts(&updated, &[project("shop", 8000)]), updated);
}

#[test]
fn it_forwards_each_domain_to_its_project_port() {
    let domains = Domains::new("/home/me/.orbel/station/domains");

    let config = domains.caddyfile(&[project("shop", 8000), project("blog", 8001)]);

    assert!(config.contains(
        "root {\n\t\t\t\tformat pem_file\n\t\t\t\tcert \"/home/me/.orbel/station/domains/authority.crt\"\n\t\t\t}"
    ));
    assert!(config.contains("key \"/home/me/.orbel/station/domains/issuer.key\""));
    assert!(config.contains(
        "shop.test {
"
    ));
    assert!(config.contains("reverse_proxy 127.0.0.1:8000 {"));
    assert!(config.contains(
        "blog.test {
"
    ));
    assert!(config.contains("reverse_proxy 127.0.0.1:8001 {"));
    assert_eq!(config.matches("abort @outside").count(), 2);
    assert!(!domains.is_enabled());
}

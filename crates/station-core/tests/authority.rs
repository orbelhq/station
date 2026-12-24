use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use rcgen::{CertificateParams, DnType, Issuer, KeyPair, SanType};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, UnixTime};
use station_core::Authority;
use tempfile::TempDir;
use webpki::{anchor_from_trusted_cert, EndEntityCert, Error, KeyUsage};

/// What a browser that trusts the authority says of a certificate for `name`, signed with the key on the disk.
fn verdict(authority: &Authority, name: SanType) -> Result<Result<(), Error>, Box<dyn std::error::Error>> {
    let root = CertificateDer::from_pem_file(authority.certificate())?;
    let issuer = CertificateDer::from_pem_file(authority.issuer_certificate())?;
    let mut signer = CertificateParams::default();
    signer
        .distinguished_name
        .push(DnType::CommonName, "Orbel Station .test Issuer");
    let key = KeyPair::from_pem(&std::fs::read_to_string(authority.issuer_key())?)?;
    let mut site = CertificateParams::default();
    site.subject_alt_names = vec![name];
    let site = site.signed_by(&KeyPair::generate()?, &Issuer::new(signer, key))?;

    let anchors = [anchor_from_trusted_cert(&root)?];
    let issuers = [issuer];
    let site = EndEntityCert::try_from(site.der())?;

    let verified = site.verify_for_usage(
        webpki::ALL_VERIFICATION_ALGS,
        &anchors,
        &issuers,
        UnixTime::since_unix_epoch(Duration::from_secs(1_800_000_000)),
        KeyUsage::server_auth(),
        None,
        None,
    );

    Ok(verified.map(|_| ()))
}

#[test]
fn it_signs_only_for_domains_under_test() {
    let dir = TempDir::new().unwrap();
    let authority = Authority::new(dir.path());
    authority.create().unwrap();
    let domain = |name: &str| SanType::DnsName(name.try_into().unwrap());

    assert_eq!(verdict(&authority, domain("shop.test")).unwrap(), Ok(()));

    for refused in [
        domain("orbelhq.com"),
        domain("shop.test.com"),
        domain("mytest"),
        SanType::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST)),
        SanType::IpAddress(IpAddr::V6(Ipv6Addr::LOCALHOST)),
    ] {
        assert_eq!(
            verdict(&authority, refused).unwrap(),
            Err(Error::NameConstraintViolation)
        );
    }
}

#[test]
fn it_creates_the_authority_once() {
    let dir = TempDir::new().unwrap();
    let authority = Authority::new(dir.path().join("domains"));

    authority.create().unwrap();
    let first = std::fs::read(authority.certificate()).unwrap();
    authority.create().unwrap();

    assert_eq!(std::fs::read(authority.certificate()).unwrap(), first);
}

#[test]
fn it_writes_only_the_key_of_the_issuer() {
    let dir = TempDir::new().unwrap();
    let authority = Authority::new(dir.path());

    authority.create().unwrap();

    let keys = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|file| std::fs::read_to_string(file).unwrap().contains("PRIVATE KEY"));
    assert_eq!(keys.collect::<Vec<_>>(), [authority.issuer_key()]);
}

#[cfg(unix)]
#[test]
fn it_keeps_its_key_from_other_accounts_even_over_an_open_file() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new().unwrap();
    let authority = Authority::new(dir.path());
    std::fs::write(authority.issuer_key(), "left by a setup cut short").unwrap();
    std::fs::set_permissions(authority.issuer_key(), std::fs::Permissions::from_mode(0o644)).unwrap();

    authority.create().unwrap();

    let mode = std::fs::metadata(authority.issuer_key()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn it_starts_again_when_the_key_of_the_issuer_is_missing() {
    let dir = TempDir::new().unwrap();
    let authority = Authority::new(dir.path());
    std::fs::write(
        authority.certificate(),
        "the authority of 0.1.0, its key deleted by hand",
    )
    .unwrap();

    authority.create().unwrap();

    assert_eq!(
        verdict(&authority, SanType::DnsName("shop.test".try_into().unwrap())).unwrap(),
        Ok(())
    );
}

use std::io::Write;
use std::path::{Path, PathBuf};

use rcgen::{
    BasicConstraints, CertificateParams, CertifiedIssuer, CidrSubnet, DnType, ExtendedKeyUsagePurpose, GeneralSubtree,
    IsCa, KeyPair, KeyUsagePurpose, NameConstraints,
};

use crate::{Error, Result};

/// The local certificate authority that the system trusts, limited to web servers under `.test`. Its key signs one
/// issuer, with the same limits, and is never written: no file can issue a certificate for any other domain.
#[derive(Debug, Clone)]
pub struct Authority {
    folder: PathBuf,
}

impl Authority {
    #[must_use]
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        Self { folder: folder.into() }
    }

    /// The certificate that the system trusts.
    #[must_use]
    pub fn certificate(&self) -> PathBuf {
        self.folder.join("authority.crt")
    }

    /// The certificate of the issuer, which signs the ones of the projects.
    #[must_use]
    pub fn issuer_certificate(&self) -> PathBuf {
        self.folder.join("issuer.crt")
    }

    #[must_use]
    pub fn issuer_key(&self) -> PathBuf {
        self.folder.join("issuer.key")
    }

    /// Creates the authority and its issuer once. The certificate of the authority comes last: it is there only when
    /// the rest is.
    pub fn create(&self) -> Result<()> {
        if self.certificate().is_file() && self.issuer_key().is_file() {
            return Ok(());
        }

        let failed = |error: rcgen::Error| Error::Certificate(error.to_string());
        let root_key = KeyPair::generate().map_err(failed)?;
        let root =
            CertifiedIssuer::self_signed(limited("Orbel Station .test Authority", 1), root_key).map_err(failed)?;
        let key = KeyPair::generate().map_err(failed)?;
        let mut params = limited("Orbel Station .test Issuer", 0);
        params.use_authority_key_identifier_extension = true;
        let issuer = params.signed_by(&key, &root).map_err(failed)?;

        std::fs::create_dir_all(&self.folder)?;
        write_private(&self.issuer_key(), &key.serialize_pem())?;
        std::fs::write(self.issuer_certificate(), issuer.pem())?;

        Ok(std::fs::write(self.certificate(), root.pem())?)
    }

    /// Whether the authority is the one of version 0.1.0, which could sign for any domain.
    #[must_use]
    pub fn is_unlimited(&self) -> bool {
        self.unlimited_key().is_file()
    }

    /// Deletes the authority of version 0.1.0. Its key goes last, so that a deletion cut short starts again.
    pub fn delete_unlimited(&self) -> Result<()> {
        if self.certificate().is_file() {
            std::fs::remove_file(self.certificate())?;
        }

        Ok(std::fs::remove_file(self.unlimited_key())?)
    }

    fn unlimited_key(&self) -> PathBuf {
        self.folder.join("authority.key")
    }
}

/// An authority that signs only for web servers under `.test`, with at most `below` authorities under it.
fn limited(name: &str, below: u8) -> CertificateParams {
    let mut params = CertificateParams::default();
    params.distinguished_name.push(DnType::CommonName, name);
    params.is_ca = IsCa::Ca(BasicConstraints::Constrained(below));
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    params.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![GeneralSubtree::DnsName("test".to_owned())],
        // A limit on domains says nothing of IP addresses: refuse them all.
        excluded_subtrees: vec![
            GeneralSubtree::IpAddress(CidrSubnet::V4([0; 4], [0; 4])),
            GeneralSubtree::IpAddress(CidrSubnet::V6([0; 16], [0; 16])),
        ],
    });
    params.not_after = rcgen::date_time_ymd(2046, 1, 1);

    params
}

/// Writes a file that only its owner can read, from its creation on.
fn write_private(path: &Path, content: &str) -> Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let mut file = options.open(path)?;

    // The mode above counts only for a new file.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }

    Ok(file.write_all(content.as_bytes())?)
}

use anyhow::{Context, Result};
use rcgen::{BasicConstraints, CertificateParams, DistinguishedName, DnType, IsCa, KeyPair};
use std::fs;
use std::path::PathBuf;

use crate::utils::crypto;

pub struct TlsManager {
    root_cert_pem: Option<String>,
    root_key_pem: Option<String>,
    cert_cache: PathBuf,
}

impl TlsManager {
    pub fn new() -> Result<Self> {
        let cert_cache = crypto::orvion_data_dir().join("ca/certs");
        fs::create_dir_all(&cert_cache)?;

        let mut mgr = Self {
            root_cert_pem: None,
            root_key_pem: None,
            cert_cache,
        };

        mgr.load_or_create_ca()?;
        Ok(mgr)
    }

    fn load_or_create_ca(&mut self) -> Result<()> {
        let ca_dir = crypto::orvion_data_dir().join("ca");
        let cert_path = ca_dir.join("orvion_root.pem");
        let key_path = ca_dir.join("orvion_root.key");

        if cert_path.exists() && key_path.exists() {
            self.root_cert_pem = Some(fs::read_to_string(&cert_path)?);
            self.root_key_pem = Some(fs::read_to_string(&key_path)?);
        } else {
            let mut params = CertificateParams::default();
            params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
            let mut dn = DistinguishedName::new();
            dn.push(DnType::OrganizationName, "Orvion Security Toolkit");
            dn.push(DnType::CommonName, "Orvion Root CA");
            params.distinguished_name = dn;

            let key_pair = KeyPair::generate()?;
            let cert = params.self_signed(&key_pair)?;
            let cert_pem = cert.pem();
            let key_pem = key_pair.serialize_pem();

            fs::write(&cert_path, &cert_pem)?;
            fs::write(&key_path, &key_pem)?;

            self.root_cert_pem = Some(cert_pem);
            self.root_key_pem = Some(key_pem);
        }

        Ok(())
    }

    pub fn get_or_create_leaf(&self, hostname: &str) -> Result<(String, String)> {
        let sanitized = hostname.replace(':', "_");
        let cert_path = self.cert_cache.join(format!("{}.pem", sanitized));
        let key_path = self.cert_cache.join(format!("{}.key", sanitized));

        if cert_path.exists() && key_path.exists() {
            let cert_pem = fs::read_to_string(&cert_path)?;
            let key_pem = fs::read_to_string(&key_path)?;
            return Ok((cert_pem, key_pem));
        }

        let root_key_pem = self.root_key_pem.as_ref().context("Root key not found")?;
        let root_key = KeyPair::from_pem(root_key_pem)?;
        let root_cert_pem = self.root_cert_pem.as_ref().context("Root cert not found")?;

        let root_cert_params = CertificateParams::from_ca_cert_pem(root_cert_pem)?;
        let root_cert = root_cert_params.self_signed(&root_key)?;

        let mut params = CertificateParams::new(vec![hostname.to_string()])?;
        let mut dn = DistinguishedName::new();
        dn.push(DnType::CommonName, hostname);
        params.distinguished_name = dn;

        let leaf_key = KeyPair::generate()?;
        let cert = params.signed_by(&leaf_key, &root_cert, &root_key)?;
        let cert_pem = cert.pem();
        let key_pem = leaf_key.serialize_pem();

        fs::write(&cert_path, &cert_pem)?;
        fs::write(&key_path, &key_pem)?;

        Ok((cert_pem, key_pem))
    }

    pub fn root_cert_pem(&self) -> Option<&str> {
        self.root_cert_pem.as_deref()
    }
}

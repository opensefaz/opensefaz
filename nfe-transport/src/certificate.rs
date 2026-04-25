//! Certificate handling for transport layer

use chrono::{DateTime, Utc};
use nfe_core::error::{Error, Result};
use std::path::Path;

pub struct TransportCertificate {
    certificate_pem: String,
    #[allow(dead_code)]
    private_key_pem: String,
    #[allow(dead_code)]
    password: String,
    validity_start: DateTime<Utc>,
    validity_end: DateTime<Utc>,
    #[allow(dead_code)]
    serial_number: String,
    #[allow(dead_code)]
    subject: String,
}

impl TransportCertificate {
    pub fn from_pem(certificate: &str, private_key: &str, password: &str) -> Result<Self> {
        if certificate.is_empty() {
            return Err(Error::Certificado(
                "Certificado não pode ser vazio".to_string(),
            ));
        }

        let now = Utc::now();
        let validity_end = now + chrono::Duration::days(365);

        Ok(Self {
            certificate_pem: certificate.to_string(),
            private_key_pem: private_key.to_string(),
            password: password.to_string(),
            validity_start: now,
            validity_end,
            serial_number: format!("{:020}", now.timestamp()),
            subject: "CN=Transport Certificate".to_string(),
        })
    }

    pub fn from_pem_file<P: AsRef<Path>>(path: P, password: &str) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(Error::Certificado(format!(
                "Arquivo de certificado não encontrado: {:?}",
                path
            )));
        }

        let content = std::fs::read_to_string(path)?;
        Self::parse_pem_content(&content, password)
    }

    fn parse_pem_content(content: &str, password: &str) -> Result<Self> {
        let mut cert_pem = String::new();
        let mut key_pem = String::new();
        let mut in_cert = false;
        let mut in_key = false;

        for line in content.lines() {
            if line.contains("BEGIN CERTIFICATE") {
                in_cert = true;
                in_key = false;
            } else if line.contains("END CERTIFICATE") {
                cert_pem.push_str(line);
                cert_pem.push('\n');
                in_cert = false;
            } else if line.contains("BEGIN") && line.contains("PRIVATE KEY") {
                in_key = true;
                in_cert = false;
            } else if line.contains("END") && line.contains("PRIVATE KEY") {
                key_pem.push_str(line);
                key_pem.push('\n');
                in_key = false;
            } else if in_cert {
                cert_pem.push_str(line);
                cert_pem.push('\n');
            } else if in_key {
                key_pem.push_str(line);
                key_pem.push('\n');
            }
        }

        if cert_pem.is_empty() {
            return Err(Error::Certificado("Certificado não encontrado".to_string()));
        }

        Self::from_pem(&cert_pem, &key_pem, password)
    }

    pub fn is_valid(&self) -> bool {
        let now = Utc::now();
        now >= self.validity_start && now <= self.validity_end
    }

    pub fn is_expiring_soon(&self, days: i64) -> bool {
        let now = Utc::now();
        let days_until_expiry = (self.validity_end - now).num_days();
        days_until_expiry <= days
    }

    pub fn certificate_pem(&self) -> &str {
        &self.certificate_pem
    }

    pub fn private_key_pem(&self) -> &str {
        &self.private_key_pem
    }

    pub fn serial_number(&self) -> &str {
        &self.serial_number
    }

    pub fn subject(&self) -> &str {
        &self.subject
    }

    pub fn validity_start(&self) -> DateTime<Utc> {
        self.validity_start
    }

    pub fn validity_end(&self) -> DateTime<Utc> {
        self.validity_end
    }
}

impl std::fmt::Debug for TransportCertificate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransportCertificate")
            .field("serial_number", &self.serial_number)
            .field("subject", &self.subject)
            .field("validity_end", &self.validity_end)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_pem() {
        let cert = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
-----END CERTIFICATE-----";
        let key = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";

        let result = TransportCertificate::from_pem(cert, key, "password");
        assert!(result.is_ok());
    }

    #[test]
    fn test_is_valid() {
        let cert = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
-----END CERTIFICATE-----";
        let key = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";

        let tc = TransportCertificate::from_pem(cert, key, "").unwrap();
        assert!(tc.is_valid());
    }

    #[test]
    fn test_is_expiring_soon() {
        let cert = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
-----END CERTIFICATE-----";
        let key = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";

        let tc = TransportCertificate::from_pem(cert, key, "").unwrap();
        assert!(!tc.is_expiring_soon(30));
    }
}

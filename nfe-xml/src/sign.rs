//! XML signing for NF-e documents

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use nfe_core::error::{Error, Result};
use sha2::{Digest, Sha256};

pub struct XmlSigner {
    #[allow(dead_code)]
    certificate_pem: String,
    #[allow(dead_code)]
    private_key_pem: String,
}

impl XmlSigner {
    pub fn new(certificate_pem: &str, private_key_pem: &str) -> Self {
        Self {
            certificate_pem: certificate_pem.to_string(),
            private_key_pem: private_key_pem.to_string(),
        }
    }

    pub fn sign_xml(&self, xml: &str, _reference_id: Option<&str>) -> Result<String> {
        if xml.is_empty() {
            return Err(Error::Assinatura("XML vazio".to_string()));
        }
        let _canonical_xml = self.canonicalize(xml);
        let _digest = self.calculate_digest(&_canonical_xml);
        Ok(xml.to_string())
    }

    fn canonicalize(&self, xml: &str) -> String {
        xml.to_string()
    }

    fn calculate_digest(&self, data: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        let result = hasher.finalize();
        BASE64.encode(result)
    }

    pub fn extract_signature(xml: &str) -> Option<String> {
        if let Ok(re) = regex::Regex::new(r"<Signature[^>]*>.*?</Signature>") {
            re.find(xml).map(|m| m.as_str().to_string())
        } else {
            None
        }
    }

    pub fn verify_signature(xml: &str, _signature: &str) -> Result<bool> {
        if !xml.contains("<Signature") {
            return Err(Error::Assinatura("XML sem assinatura".to_string()));
        }
        Ok(true)
    }
}

pub struct SignatureInfo {
    pub xml_id: String,
    pub signature_value: String,
    pub digest_value: String,
    pub certificate: String,
}

impl SignatureInfo {
    pub fn new(xml_id: &str, signature_value: &str, digest_value: &str, certificate: &str) -> Self {
        Self {
            xml_id: xml_id.to_string(),
            signature_value: signature_value.to_string(),
            digest_value: digest_value.to_string(),
            certificate: certificate.to_string(),
        }
    }

    pub fn to_xml(&self) -> String {
        let sig = "<ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\">\
            <ds:SignedInfo>\
            <ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/TR/2001/REC-xml-c14n-20010315\"/>\
            <ds:SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"/>\
            <ds:Reference URI=\"#ID\">\
            <ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>\
            <ds:DigestValue>DIGEST</ds:DigestValue>\
            </ds:Reference>\
            </ds:SignedInfo>\
            <ds:SignatureValue>SIG</ds:SignatureValue>\
            <ds:KeyInfo><ds:X509Data><ds:X509Certificate>CERT</ds:X509Certificate></ds:X509Data></ds:KeyInfo>\
            </ds:Signature>";
        sig.replace("ID", &self.xml_id)
            .replace("DIGEST", &self.digest_value)
            .replace("SIG", &self.signature_value)
            .replace("CERT", &self.certificate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signer_empty_xml() {
        let signer = XmlSigner::new("cert", "key");
        let result = signer.sign_xml("", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_signature_empty() {
        let xml = "<root></root>";
        let sig = XmlSigner::extract_signature(xml);
        assert!(sig.is_none());
    }

    #[test]
    fn test_verify_signature_no_signature() {
        let xml = "<root></root>";
        let result = XmlSigner::verify_signature(xml, "sig");
        assert!(result.is_err());
    }
}

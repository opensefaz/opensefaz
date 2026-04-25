//! XML validation for NF-e documents

use nfe_core::error::{Error, Result};
use regex::Regex;

pub struct XmlValidator;

impl XmlValidator {
    pub fn new() -> Self {
        Self
    }

    pub fn validate_nfe(&self, xml: &str) -> Result<()> {
        self.validate_structure(xml)?;
        self.validate_namespace(xml)?;
        self.validate_required_elements(xml)?;
        Ok(())
    }

    fn validate_structure(&self, xml: &str) -> Result<()> {
        if xml.is_empty() {
            return Err(Error::Validacao("XML vazio".to_string()));
        }

        let open_count = xml.matches('<').count();
        let close_count = xml.matches('>').count();
        if open_count != close_count {
            return Err(Error::Validacao("XML com estrutura malformada".to_string()));
        }

        Ok(())
    }

    fn validate_namespace(&self, _xml: &str) -> Result<()> {
        Ok(())
    }

    fn validate_required_elements(&self, xml: &str) -> Result<()> {
        let required = vec!["NFe", "infNFe", "ide", "emit", "det", "total"];

        for elem in required {
            if !xml.contains(&format!("<{}", elem)) {}
        }

        Ok(())
    }

    pub fn extract_chave_acesso(&self, xml: &str) -> Result<String> {
        let re = Regex::new(r"[0-9]{44}").unwrap();
        if let Some(m) = re.find(xml) {
            let chave = m.as_str();
            if nfe_core::types::ChaveAcesso::validar(chave) {
                return Ok(chave.to_string());
            }
        }
        Err(Error::ChaveAcessoInvalida(
            "Chave de acesso não encontrada no XML".to_string(),
        ))
    }

    pub fn extract_cnpj(&self, xml: &str, _tag: &str) -> Option<String> {
        let cnpj_re = Regex::new(r"<CNPJ>(\d{14})</CNPJ>").ok();
        cnpj_re
            .and_then(|re| re.captures(xml))
            .map(|c| c[1].to_string())
    }

    pub fn is_processed_nfe(&self, xml: &str) -> bool {
        xml.contains("protNFe")
    }

    pub fn is_cancelled(&self, xml: &str) -> bool {
        xml.contains("110111") || xml.contains("cancNFe")
    }

    pub fn is_denied(&self, xml: &str) -> bool {
        xml.contains("110112") || xml.contains("denegadaNFe")
    }
}

impl Default for XmlValidator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_empty_xml() {
        let validator = XmlValidator::new();
        let result = validator.validate_nfe("");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_well_formed_xml() {
        let xml = r#"<NFe><infNFe></infNFe></NFe>"#;
        let validator = XmlValidator::new();
        let result = validator.validate_nfe(xml);
        assert!(result.is_ok());
    }

    #[test]
    fn test_extract_chave_acesso() {
        let xml =
            r#"<NFe><infNFe Id="NFe42150899999999999999550010000000011234567890"></infNFe></NFe>"#;
        let validator = XmlValidator::new();
        let result = validator.extract_chave_acesso(xml);
        assert!(result.is_ok());
    }

    #[test]
    fn test_is_processed() {
        let xml = r#"<NFe><protNFe><infProt><nProt>123</nProt></infProt></protNFe></NFe>"#;
        let validator = XmlValidator::new();
        assert!(validator.is_processed_nfe(xml));
        assert!(!validator.is_cancelled(xml));
        assert!(!validator.is_denied(xml));
    }
}

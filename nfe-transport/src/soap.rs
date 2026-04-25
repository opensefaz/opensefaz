//! SOAP envelope construction for SEFAZ

use nfe_core::error::{Error, Result};
use std::collections::HashMap;

pub struct SoapEnvelope {
    #[allow(dead_code)]
    envelope: String,
    headers: HashMap<String, String>,
}

impl SoapEnvelope {
    pub fn new() -> Self {
        Self {
            envelope: String::new(),
            headers: HashMap::new(),
        }
    }

    pub fn with_action(mut self, action: &str) -> Self {
        self.headers
            .insert("SOAPAction".to_string(), action.to_string());
        self
    }

    pub fn build(&self, body: &str) -> String {
        let mut headers_xml = String::new();
        for (key, value) in &self.headers {
            headers_xml.push_str(&format!("<{}>{}</{}>", key, value, key));
        }

        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<soap:Envelope xmlns:soap="http://www.w3.org/2003/05/soap-envelope"
               xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
               xmlns:xsd="http://www.w3.org/2001/XMLSchema">
    <soap:Header>{}</soap:Header>
    <soap:Body>{}</soap:Body>
</soap:Envelope>"#,
            headers_xml, body
        )
    }

    pub fn build_nfe_consulta(chave_acesso: &str, tp_amb: &str) -> String {
        let body = format!(
            r#"<nfeConsultaProtocolo4:consultaProtocolo4Request xmlns:nfeConsultaProtocolo4="http://www.portalfiscal.inf.br/nfe/wsdl/NfeConsulta4">
                <nfeCabecMsg xmlns="http://www.portalfiscal.inf.br/nfe/wsdl/NfeConsulta4">
                    <cUF>42</cUF>
                    <versaoDados>4.00</versaoDados>
                </nfeCabecMsg>
                <nfeDadosMsg xmlns="http://www.portalfiscal.inf.br/nfe/wsdl/NfeConsulta4">
                    <consSitNFe versao="4.00" xmlns="http://www.portalfiscal.inf.br/nfe">
                        <tpAmb>{}</tpAmb>
                        <xServ>CONSULTAR</xServ>
                        <chNFe>{}</chNFe>
                    </consSitNFe>
                </nfeDadosMsg>
            </nfeConsultaProtocolo4:consultaProtocolo4Request>"#,
            tp_amb, chave_acesso
        );

        Self::new()
            .with_action(
                "http://www.portalfiscal.inf.br/nfe/wsdl/NfeConsulta4/consultaProtocolo4Request",
            )
            .build(&body)
    }

    pub fn build_nfe_autorizacao(xml: &str, _tp_amb: &str) -> String {
        let body = format!(
            r#"<nfeDadosMsg xmlns="http://www.portalfiscal.inf.br/nfe/wsdl/NfeAutorizacao4">
                <enviNFe versao="4.00" xmlns="http://www.portalfiscal.inf.br/nfe">
                    <idLote>000000000000001</idLote>
                    <indGlobal>0</indGlobal>
                    <NFe>{}</NFe>
                </enviNFe>
            </nfeDadosMsg>"#,
            xml
        );

        Self::new()
            .with_action("http://www.portalfiscal.inf.br/nfe/wsdl/NfeAutorizacao4/enviNFe")
            .build(&body)
    }

    pub fn build_nfe_cancelamento(
        chave_acesso: &str,
        n_prot: &str,
        x_just: &str,
        tp_amb: &str,
    ) -> String {
        let id_evento = format!("ID110111{}", chave_acesso);
        let dh_evento = chrono::Utc::now()
            .format("%Y-%m-%dT%H:%M:%S-03:00")
            .to_string();

        let det_evento = format!(
            r#"<detEvent versao="1.00" xmlns="http://www.portalfiscal.inf.br/nfe">
                <descEvento>Cancelamento</descEvento>
                <nProt>{}</nProt>
                <xJust>{}</xJust>
            </detEvent>"#,
            n_prot, x_just
        );

        let event_xml = format!(
            r#"<evento versao="1.00" xmlns="http://www.portalfiscal.inf.br/nfe">
                <infEvent Id="{}">
                    <cOrgao>42</cOrgao>
                    <tpAmb>{}</tpAmb>
                    <CNPJ>99999999999999</CNPJ>
                    <chNFe>{}</chNFe>
                    <dhEvento>{}</dhEvento>
                    <tpEvento>110111</tpEvento>
                    <nSeqEvento>1</nSeqEvento>
                    <verEvento>1.00</verEvento>
                    {}
                </infEvent>
            </evento>"#,
            id_evento, tp_amb, chave_acesso, dh_evento, det_evento
        );

        let body = format!(
            r#"<nfeDadosMsg xmlns="http://www.portalfiscal.inf.br/nfe/wsdl/RecepcaoEvento4">
                <envEvent versao="1.00" xmlns="http://www.portalfiscal.inf.br/nfe">
                    <idLote>000000000000001</idLote>
                    {}
                </envEvent>
            </nfeDadosMsg>"#,
            event_xml
        );

        Self::new()
            .with_action("http://www.portalfiscal.inf.br/nfe/wsdl/RecepcaoEvento4/recepcaoEvento")
            .build(&body)
    }

    pub fn parse_response(&self, response: &str) -> Result<String> {
        let re = regex::Regex::new(r"<xMotivo>([^<]+)</xMotivo>")
            .map_err(|e| Error::Xml(e.to_string()))?;
        if let Some(captures) = re.captures(response) {
            Ok(captures[1].to_string())
        } else {
            Err(Error::Xml(
                "Não foi possível extrair motivo da resposta".to_string(),
            ))
        }
    }

    pub fn extract_protocol(&self, response: &str) -> Result<Option<String>> {
        let re =
            regex::Regex::new(r"<nProt>([^<]+)</nProt>").map_err(|e| Error::Xml(e.to_string()))?;
        Ok(re.captures(response).map(|c| c[1].to_string()))
    }

    pub fn extract_status_code(&self, response: &str) -> Result<u16> {
        let re =
            regex::Regex::new(r"<cStat>(\d+)</cStat>").map_err(|e| Error::Xml(e.to_string()))?;
        if let Some(captures) = re.captures(response) {
            Ok(captures[1].parse().unwrap_or(0))
        } else {
            Ok(0)
        }
    }
}

impl Default for SoapEnvelope {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_envelope() {
        let envelope = SoapEnvelope::new().build("<body/>");
        assert!(envelope.contains("soap:Envelope"));
        assert!(envelope.contains("soap:Body"));
    }

    #[test]
    fn test_build_consulta() {
        let xml =
            SoapEnvelope::build_nfe_consulta("42150899999999999999550010000000011234567890", "2");
        assert!(xml.contains("consultaProtocolo4Request"));
        assert!(xml.contains("chNFe"));
    }

    #[test]
    fn test_build_cancelamento() {
        let xml = SoapEnvelope::build_nfe_cancelamento(
            "42150899999999999999550010000000011234567890",
            "142230012345678",
            "Teste de cancelamento",
            "2",
        );
        assert!(xml.contains("110111"));
        assert!(xml.contains("nProt"));
    }

    #[test]
    fn test_parse_response() {
        let envelope = SoapEnvelope::new();
        let response = r#"<Body><retConsSitNFe><xMotivo>Autorizado o uso da NF-e</xMotivo></retConsSitNFe></Body>"#;
        let motivo = envelope.parse_response(response).unwrap();
        assert_eq!(motivo, "Autorizado o uso da NF-e");
    }

    #[test]
    fn test_extract_protocol() {
        let envelope = SoapEnvelope::new();
        let response =
            r#"<Body><retConsSitNFe><nProt>142230012345678</nProt></retConsSitNFe></Body>"#;
        let prot = envelope.extract_protocol(response).unwrap();
        assert_eq!(prot, Some("142230012345678".to_string()));
    }

    #[test]
    fn test_extract_status_code() {
        let envelope = SoapEnvelope::new();
        let response = r#"<Body><retConsSitNFe><cStat>100</cStat></retConsSitNFe></Body>"#;
        let code = envelope.extract_status_code(response).unwrap();
        assert_eq!(code, 100);
    }
}

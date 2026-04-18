//! Cliente para operações com NF-e

use crate::error::{Error, Result};
use crate::config::{Config, Ambiente};
use crate::certificate::Certificado;
use crate::types::ConsultaResultado;

/// Cliente para comunicação com a SEFAZ
pub struct NfeClient {
    config: Config,
    certificado: Certificado,
    client: reqwest::Client,
}

impl NfeClient {
    /// Cria um novo cliente NF-e
    pub fn new(config: Config, certificado: Certificado) -> Result<Self> {
        config.validar()?;

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()?;

        Ok(Self {
            config,
            certificado,
            client,
        })
    }

    /// Consulta uma NF-e pela chave de acesso
    pub async fn consultar_por_chave(&self, chave_acesso: &str) -> Result<ConsultaResultado> {
        // Validação da chave de acesso
        if !crate::types::ChaveAcesso::validar(chave_acesso) {
            return Err(Error::ChaveAcessoInvalida(chave_acesso.to_string()));
        }

        // Verifica se o certificado é válido
        if !self.certificado.esta_valido() {
            return Err(Error::Certificado("Certificado expirado ou inválido".to_string()));
        }

        // Em produção, aqui seria feita a chamada SOAP para a SEFAZ
        // Esta é uma implementação de exemplo
        log::info!("Consultando NF-e com chave: {}", chave_acesso);
        
        // Simulação de resposta (em produção, chamar o webservice da SEFAZ)
        Ok(ConsultaResultado {
            ch_access: chave_acesso.to_string(),
            status: crate::types::Status::Autorizado,
            protocolo: Some("142230012345678".to_string()),
            data_autorizacao: Some(chrono::Utc::now()),
            motivo: "Autorizado o uso da NF-e".to_string(),
        })
    }

    /// Consulta o status do serviço
    pub async fn consultar_status_servico(&self) -> Result<bool> {
        log::info!("Consultando status do serviço");
        
        // Simulação - em produção consultar o webservice real
        Ok(true)
    }

    /// Obtém a URL do webservice baseado no ambiente e UF
    fn obter_url_webservice(&self, servico: &str) -> String {
        let _uf = self.config.uf.to_uppercase();
        let ambiente = if self.config.ambiente == Ambiente::Producao {
            "1"
        } else {
            "2"
        };

        // URLs de exemplo - em produção usar as URLs oficiais da SEFAZ
        match servico {
            "consulta" => format!("https://nfe{}.sefaz.gov.br/NfeConsulta/NfeConsulta.asmx", ambiente),
            "autorizacao" => format!("https://nfe{}.sefaz.gov.br/NfeAutorizacao/NfeAutorizacao.asmx", ambiente),
            "evento" => format!("https://nfe{}.sefaz.gov.br/RecepcaoEvento/RecepcaoEvento.asmx", ambiente),
            _ => String::new(),
        }
    }

    /// Assina um documento XML
    pub fn assinar_xml(&self, xml: &str) -> Result<String> {
        log::debug!("Assinando XML");
        
        // Em produção, implementar a assinatura digital com o certificado
        // Esta é apenas uma simulação
        Ok(xml.to_string())
    }

    /// Valida um XML de NF-e
    pub fn validar_xml(&self, xml: &str) -> Result<()> {
        log::debug!("Validando XML");
        
        // Em produção, validar contra o XSD da SEFAZ
        if xml.is_empty() {
            return Err(Error::Validacao("XML vazio".to_string()));
        }

        if !xml.contains("<nfe:") {
            return Err(Error::Validacao("XML não parece ser uma NF-e válida".to_string()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Ambiente;

    fn criar_cliente_test() -> NfeClient {
        let config = Config::new(
            "12345678000199".to_string(),
            "SP".to_string(),
            Ambiente::Homologacao,
        );

        // Criar um certificado mock para teste
        let conteudo_cert = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
BAMMBnRlc3RjYTAeFw0yNDAxMDEwMDAwMDBaFw0yNTAxMDEwMDAwMDBaMBExDzAN
BgNVBAMMBnRlc3RjYTCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBAL3a
-----END CERTIFICATE-----
-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";

        let certificado = Certificado::from_pem_str(conteudo_cert, "senha123").unwrap();
        
        NfeClient::new(config, certificado).unwrap()
    }

    #[tokio::test]
    async fn test_consultar_chave_invalida() {
        let client = criar_cliente_test();
        
        let resultado = client.consultar_por_chave("123").await;
        assert!(resultado.is_err());
        assert!(matches!(resultado.unwrap_err(), Error::ChaveAcessoInvalida(_)));
    }

    #[tokio::test]
    async fn test_consultar_chave_valida() {
        let client = criar_cliente_test();
        
        let chave = "42150899999999999999550010000000011234567890";
        let resultado = client.consultar_por_chave(chave).await;
        
        assert!(resultado.is_ok());
        let consulta = resultado.unwrap();
        assert_eq!(consulta.ch_access, chave);
    }

    #[tokio::test]
    async fn test_status_servico() {
        let client = criar_cliente_test();
        
        let resultado = client.consultar_status_servico().await;
        assert!(resultado.is_ok());
        assert!(resultado.unwrap());
    }

    #[test]
    fn test_validar_xml_vazio() {
        let client = criar_cliente_test();
        
        let resultado = client.validar_xml("");
        assert!(resultado.is_err());
        assert!(matches!(resultado.unwrap_err(), Error::Validacao(_)));
    }

    #[test]
    fn test_validar_xml_invalido() {
        let client = criar_cliente_test();
        
        let resultado = client.validar_xml("<xml></xml>");
        assert!(resultado.is_err());
    }

    #[test]
    fn test_assinar_xml() {
        let client = criar_cliente_test();
        
        let xml = "<nfe:NFe xmlns:nfe=\"http://www.portalfiscal.inf.br/nfe\"></nfe:NFe>";
        let resultado = client.assinar_xml(xml);
        
        assert!(resultado.is_ok());
    }

    #[test]
    fn test_obter_url_webservice() {
        let client = criar_cliente_test();
        
        let url = client.obter_url_webservice("consulta");
        assert!(url.contains("homologacao") || url.contains("2"));
        
        let url = client.obter_url_webservice("autorizacao");
        assert!(url.contains("NfeAutorizacao"));
    }
}

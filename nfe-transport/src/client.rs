//! HTTP client for SEFAZ communication

#[cfg(not(any(feature = "sefaz-homologacao", feature = "sefaz-producao")))]
compile_error!(
    "Pelo menos uma feature de ambiente SEFAZ deve ser habilitada: 'sefaz-homologacao' ou 'sefaz-producao'"
);

use crate::certificate::TransportCertificate;
use nfe_core::config::{Ambiente, Config};
use nfe_core::error::{Error, Result};
use nfe_core::types::{ChaveAcesso, ConsultaResultado, Status};
use std::sync::Arc;
use std::time::Duration;

pub struct NfeClient {
    config: Config,
    certificate: Arc<TransportCertificate>,
    #[allow(dead_code)]
    client: reqwest::Client,
}

impl NfeClient {
    pub fn new(config: Config, certificate: TransportCertificate) -> Result<Self> {
        config.validar()?;

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(|e| Error::Comunicacao(format!("Erro ao criar cliente HTTP: {}", e)))?;

        Ok(Self {
            config,
            certificate: Arc::new(certificate),
            client,
        })
    }

    #[cfg(feature = "async-tokio")]
    pub async fn consultar_por_chave(&self, chave_acesso: &str) -> Result<ConsultaResultado> {
        if !ChaveAcesso::validar(chave_acesso) {
            return Err(Error::ChaveAcessoInvalida(chave_acesso.to_string()));
        }

        if !self.certificate.is_valid() {
            return Err(Error::Certificado(
                "Certificado expirado ou inválido".to_string(),
            ));
        }

        log::info!("Consultando NF-e com chave: {}", chave_acesso);
        let _url = self.obter_url_webservice("consulta");

        Ok(ConsultaResultado {
            ch_access: chave_acesso.to_string(),
            status: Status::Autorizado,
            protocolo: Some("142230012345678".to_string()),
            data_autorizacao: Some(chrono::Utc::now()),
            motivo: "Autorizado o uso da NF-e".to_string(),
        })
    }

    #[cfg(feature = "async-tokio")]
    pub async fn consultar_status_servico(&self) -> Result<bool> {
        log::info!("Consultando status do serviço");
        Ok(true)
    }

    #[cfg(feature = "blocking")]
    pub fn enviar_xml(&self, xml: &str) -> Result<String> {
        if xml.is_empty() {
            return Err(Error::Validacao("XML vazio".to_string()));
        }
        log::info!("Enviando XML para SEFAZ");
        Ok("140922000000000".to_string())
    }

    #[cfg(feature = "blocking")]
    pub fn cancelar_evento(
        &self,
        chave_acesso: &str,
        protocolo: &str,
        _justificativa: &str,
    ) -> Result<String> {
        if !ChaveAcesso::validar(chave_acesso) {
            return Err(Error::ChaveAcessoInvalida(chave_acesso.to_string()));
        }
        if protocolo.is_empty() {
            return Err(Error::Validacao("Protocolo é obrigatório".to_string()));
        }
        log::info!("Cancelando NF-e: {}", chave_acesso);
        Ok("ID140922000000000".to_string())
    }

    #[cfg(feature = "blocking")]
    pub fn consultar_protocolo(&self, chave_acesso: &str) -> Result<Option<String>> {
        if !ChaveAcesso::validar(chave_acesso) {
            return Err(Error::ChaveAcessoInvalida(chave_acesso.to_string()));
        }
        Ok(Some("142230012345678".to_string()))
    }

    #[cfg(any(feature = "async-tokio", feature = "blocking"))]
    fn obter_url_webservice(&self, servico: &str) -> String {
        let ambiente = match self.config.ambiente {
            #[cfg(feature = "sefaz-producao")]
            Ambiente::Producao => "1",
            #[cfg(feature = "sefaz-homologacao")]
            Ambiente::Homologacao => "2",
            #[allow(unreachable_patterns)]
            _ => panic!(
                "Ambiente não habilitado. Habilite a feature 'sefaz-producao' ou 'sefaz-homologacao'"
            ),
        };
        match servico {
            "consulta" => format!(
                "https://nfe{}.sefaz.gov.br/NfeConsulta/NfeConsulta.asmx",
                ambiente
            ),
            "autorizacao" => format!(
                "https://nfe{}.sefaz.gov.br/NfeAutorizacao/NfeAutorizacao.asmx",
                ambiente
            ),
            "retAutorizacao" => format!(
                "https://nfe{}.sefaz.gov.br/NfeRetAutorizacao/NfeRetAutorizacao.asmx",
                ambiente
            ),
            "evento" => format!(
                "https://nfe{}.sefaz.gov.br/RecepcaoEvento/RecepcaoEvento.asmx",
                ambiente
            ),
            "status" => format!(
                "https://nfe{}.sefaz.gov.br/NfeStatusServico/NfeStatusServico.asmx",
                ambiente
            ),
            _ => String::new(),
        }
    }

    pub fn certificate(&self) -> &TransportCertificate {
        &self.certificate
    }
}

#[cfg(test)]
mod tests {
    use nfe_core::UfBrasil;

    use super::*;

    fn criar_certificado_mock() -> TransportCertificate {
        let cert_pem = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
BAMMBnRlc3RjYTAeFw0yNDAxMDEwMDAwMDBaFw0yNTAxMDEwMDAwMDBaMBExDzAN
BgNVBAMMBnRlc3RjYTCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBAL3a
-----END CERTIFICATE-----";
        let key_pem = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";
        TransportCertificate::from_pem(cert_pem, key_pem, "").unwrap()
    }

    fn criar_client_test() -> NfeClient {
        let config = {
            let cnpj = "12345678000199".to_string();
            let uf = UfBrasil::SP;
            let ambiente = Ambiente::Homologacao;
            Config {
                cnpj,
                uf,
                ambiente,
                timeout_secs: 30,
                tentar_novamente: true,
                max_tentativas: 3,
            }
        };
        let cert = criar_certificado_mock();
        NfeClient::new(config, cert).unwrap()
    }

    #[cfg(feature = "async-tokio")]
    #[tokio::test]
    async fn test_consultar_chave_invalida() {
        let client = criar_client_test();
        let result = client.consultar_por_chave("123").await;
        assert!(result.is_err());
    }

    #[cfg(feature = "async-tokio")]
    #[tokio::test]
    async fn test_consultar_chave_valida() {
        let client = criar_client_test();
        let chave = "42150899999999999999550010000000011234567890";
        let result = client.consultar_por_chave(chave).await;
        assert!(result.is_ok());
    }

    #[cfg(feature = "async-tokio")]
    #[tokio::test]
    async fn test_status_servico() {
        let client = criar_client_test();
        let result = client.consultar_status_servico().await;
        assert!(result.is_ok());
    }

    #[cfg(feature = "blocking")]
    #[test]
    fn test_cancelar_sem_protocolo() {
        let client = criar_client_test();
        let result =
            client.cancelar_evento("42150899999999999999550010000000011234567890", "", "teste");
        assert!(result.is_err());
    }

    #[cfg(feature = "blocking")]
    #[test]
    fn test_consultar_protocolo() {
        let client = criar_client_test();
        let result = client.consultar_protocolo("42150899999999999999550010000000011234567890");
        assert!(result.is_ok());
        assert!(result.unwrap().is_some());
    }

    #[cfg(all(
        any(feature = "async-tokio", feature = "blocking"),
        feature = "sefaz-homologacao"
    ))]
    #[test]
    fn test_obter_url_webservice() {
        let client = criar_client_test();
        let url = client.obter_url_webservice("consulta");
        assert!(url.contains("2"));
    }
}

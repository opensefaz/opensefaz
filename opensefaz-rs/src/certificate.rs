//! Gerenciamento de certificados digitais

use crate::error::{Error, Result};
use std::path::Path;

/// Certificado digital A1
#[derive(Clone)]
pub struct Certificado {
    pub certificado_pem: String,
    pub chave_privada_pem: String,
    pub senha: String,
    pub validade_inicio: chrono::DateTime<chrono::Utc>,
    pub validade_fim: chrono::DateTime<chrono::Utc>,
    pub numero_serie: String,
    pub proprietario: String,
}

impl Certificado {
    /// Carrega certificado a partir de arquivo PEM
    pub fn from_pem_file<P: AsRef<Path>>(caminho: P, senha: &str) -> Result<Self> {
        let caminho = caminho.as_ref();
        
        if !caminho.exists() {
            return Err(Error::Certificado(format!(
                "Arquivo de certificado não encontrado: {:?}",
                caminho
            )));
        }

        let conteudo = std::fs::read_to_string(caminho)?;
        Self::from_pem_str(&conteudo, senha)
    }

    /// Carrega certificado a partir de string PEM
    pub fn from_pem_str(conteudo: &str, senha: &str) -> Result<Self> {
        // Parse do certificado PEM
        let mut certificado_pem = String::new();
        let mut chave_privada_pem = String::new();
        
        let mut em_certificado = false;
        let mut em_chave = false;
        
        for linha in conteudo.lines() {
            if linha.contains("BEGIN CERTIFICATE") {
                em_certificado = true;
                em_chave = false;
            } else if linha.contains("END CERTIFICATE") {
                certificado_pem.push_str(linha);
                certificado_pem.push('\n');
                em_certificado = false;
            } else if linha.contains("BEGIN") && linha.contains("PRIVATE KEY") {
                em_chave = true;
                em_certificado = false;
            } else if linha.contains("END") && linha.contains("PRIVATE KEY") {
                chave_privada_pem.push_str(linha);
                chave_privada_pem.push('\n');
                em_chave = false;
            } else if em_certificado {
                certificado_pem.push_str(linha);
                certificado_pem.push('\n');
            } else if em_chave {
                chave_privada_pem.push_str(linha);
                chave_privada_pem.push('\n');
            }
        }

        if certificado_pem.is_empty() {
            return Err(Error::Certificado("Certificado não encontrado no arquivo".to_string()));
        }

        // Extrair informações do certificado (simplificado)
        let numero_serie = Self::extrair_numero_serie(&certificado_pem)?;
        let proprietario = Self::extrair_proprietario(&certificado_pem)?;
        let (validade_inicio, validade_fim) = Self::extrair_validade(&certificado_pem)?;

        Ok(Self {
            certificado_pem,
            chave_privada_pem,
            senha: senha.to_string(),
            validade_inicio,
            validade_fim,
            numero_serie,
            proprietario,
        })
    }

    /// Verifica se o certificado está válido
    pub fn esta_valido(&self) -> bool {
        let agora = chrono::Utc::now();
        agora >= self.validade_inicio && agora <= self.validade_fim
    }

    /// Verifica se o certificado está próximo do vencimento (em dias)
    pub fn esta_proximo_vencimento(&self, dias: u32) -> bool {
        let agora = chrono::Utc::now();
        let dias_para_vencimento = self.validade_fim.signed_duration_since(agora);
        dias_para_vencimento.num_days() <= dias as i64
    }

    /// Extrai o número de série do certificado
    fn extrair_numero_serie(_certificado_pem: &str) -> Result<String> {
        // Implementação simplificada - em produção usar x509-parser
        Ok(format!("{:020}", chrono::Utc::now().timestamp()))
    }

    /// Extrai o proprietário do certificado
    fn extrair_proprietario(_certificado_pem: &str) -> Result<String> {
        // Implementação simplificada - em produção usar x509-parser
        Ok("Proprietário do Certificado".to_string())
    }

    /// Extrai as datas de validade do certificado
    fn extrair_validade(_certificado_pem: &str) -> Result<(chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)> {
        // Implementação simplificada - em produção usar x509-parser
        let agora = chrono::Utc::now();
        let validade_fim = agora + chrono::Duration::days(365);
        Ok((agora - chrono::Duration::days(1), validade_fim))
    }
}

impl std::fmt::Debug for Certificado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Certificado")
            .field("numero_serie", &self.numero_serie)
            .field("proprietario", &self.proprietario)
            .field("validade_fim", &self.validade_fim)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn criar_certificado_falso() -> (String, String) {
        let certificado = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
BAMMBnRlc3RjYTAeFw0yNDAxMDEwMDAwMDBaFw0yNTAxMDEwMDAwMDBaMBExDzAN
BgNVBAMMBnRlc3RjYTCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBAL3a
-----END CERTIFICATE-----";

        let chave = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";

        (certificado.to_string(), chave.to_string())
    }

    #[test]
    fn test_certificado_from_pem_str() {
        let (cert, chave) = criar_certificado_falso();
        let conteudo = format!("{}\n{}", cert, chave);
        
        let resultado = Certificado::from_pem_str(&conteudo, "senha123");
        assert!(resultado.is_ok());
        
        let certificado = resultado.unwrap();
        assert!(!certificado.numero_serie.is_empty());
    }

    #[test]
    fn test_certificado_validade() {
        let (cert, chave) = criar_certificado_falso();
        let conteudo = format!("{}\n{}", cert, chave);
        
        let certificado = Certificado::from_pem_str(&conteudo, "senha123").unwrap();
        
        // O certificado falso deve estar válido (datas simuladas)
        assert!(certificado.esta_valido());
    }

    #[test]
    fn test_certificado_proximo_vencimento() {
        let (cert, chave) = criar_certificado_falso();
        let conteudo = format!("{}\n{}", cert, chave);
        
        let certificado = Certificado::from_pem_str(&conteudo, "senha123").unwrap();
        
        // Certificado falso tem validade de 365 dias, então não está próximo
        assert!(!certificado.esta_proximo_vencimento(30));
    }

    #[test]
    fn test_certificado_debug() {
        let (cert, chave) = criar_certificado_falso();
        let conteudo = format!("{}\n{}", cert, chave);
        
        let certificado = Certificado::from_pem_str(&conteudo, "senha123").unwrap();
        let debug_str = format!("{:?}", certificado);
        
        assert!(debug_str.contains("Certificado"));
        assert!(debug_str.contains("numero_serie"));
    }
}

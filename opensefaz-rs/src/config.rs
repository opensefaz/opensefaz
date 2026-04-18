//! Configuração do cliente OpenSefaz

use crate::error::{Error, Result};

/// Ambiente de operação
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ambiente {
    Homologacao,
    Producao,
}

impl Ambiente {
    pub fn codigo(&self) -> u8 {
        match self {
            Ambiente::Homologacao => 2,
            Ambiente::Producao => 1,
        }
    }
}

/// Configuração do cliente
#[derive(Debug, Clone)]
pub struct Config {
    pub cnpj: String,
    pub uf: String,
    pub ambiente: Ambiente,
    pub timeout_secs: u64,
    pub tentar_novamente: bool,
    pub max_tentativas: u32,
}

impl Config {
    /// Cria uma nova configuração
    pub fn new(cnpj: String, uf: String, ambiente: Ambiente) -> Self {
        Self {
            cnpj,
            uf,
            ambiente,
            timeout_secs: 30,
            tentar_novamente: true,
            max_tentativas: 3,
        }
    }

    /// Valida a configuração
    pub fn validar(&self) -> Result<()> {
        if self.cnpj.len() != 14 {
            return Err(Error::Config("CNPJ deve ter 14 dígitos".to_string()));
        }

        if !self.cnpj.chars().all(|c| c.is_ascii_digit()) {
            return Err(Error::Config("CNPJ deve conter apenas números".to_string()));
        }

        if self.uf.len() != 2 {
            return Err(Error::Config("UF deve ter 2 caracteres".to_string()));
        }

        Ok(())
    }

    /// Define o timeout para requisições
    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = timeout_secs;
        self
    }

    /// Define se deve tentar novamente em caso de erro
    pub fn with_retry(mut self, tentar: bool, max_tentativas: u32) -> Self {
        self.tentar_novamente = tentar;
        self.max_tentativas = max_tentativas;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_new() {
        let config = Config::new(
            "99999999999999".to_string(),
            "99".to_string(),
            Ambiente::Homologacao,
        );

        assert_eq!(config.cnpj, "99999999999999");
        assert_eq!(config.uf, "99");
        assert_eq!(config.ambiente, Ambiente::Homologacao);
        assert_eq!(config.timeout_secs, 30);
    }

    #[test]
    fn test_config_validar_sucesso() {
        let config = Config::new(
            "12345678000199".to_string(),
            "SP".to_string(),
            Ambiente::Producao,
        );

        assert!(config.validar().is_ok());
    }

    #[test]
    fn test_config_validar_cnpj_invalido() {
        let config = Config::new(
            "123".to_string(),
            "SP".to_string(),
            Ambiente::Producao,
        );

        assert!(config.validar().is_err());
    }

    #[test]
    fn test_config_validar_uf_invalida() {
        let config = Config::new(
            "12345678000199".to_string(),
            "S".to_string(),
            Ambiente::Producao,
        );

        assert!(config.validar().is_err());
    }

    #[test]
    fn test_ambiente_codigo() {
        assert_eq!(Ambiente::Homologacao.codigo(), 2);
        assert_eq!(Ambiente::Producao.codigo(), 1);
    }

    #[test]
    fn test_config_builder_pattern() {
        let config = Config::new(
            "12345678000199".to_string(),
            "SP".to_string(),
            Ambiente::Producao,
        )
        .with_timeout(60)
        .with_retry(true, 5);

        assert_eq!(config.timeout_secs, 60);
        assert_eq!(config.max_tentativas, 5);
    }
}

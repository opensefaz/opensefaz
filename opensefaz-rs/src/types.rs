//! Tipos e estruturas de dados para documentos fiscais

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Versão do leiaute da NF-e
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Versao {
    #[serde(rename = "4.00")]
    V4_00,
}

/// Tipo de operação
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoOperacao {
    #[serde(rename = "0")]
    Entrada,
    #[serde(rename = "1")]
    Saida,
}

/// Modelo do documento fiscal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modelo {
    #[serde(rename = "55")]
    NFe,
    #[serde(rename = "65")]
    NFCe,
}

/// Status do documento
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Autorizado,
    Cancelado,
    Denegado,
    NaoVinculado,
    Rejeitado,
    EmProcessamento,
    Desconhecido,
}

/// Resultado da consulta de NF-e
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultaResultado {
    pub ch_access: String,
    pub status: Status,
    pub protocolo: Option<String>,
    pub data_autorizacao: Option<DateTime<Utc>>,
    pub motivo: String,
}

/// Informações do emitente
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Emitente {
    pub cnpj: String,
    pub razao_social: String,
    pub nome_fantasia: Option<String>,
    pub inscricao_estadual: String,
    pub cnae: Option<String>,
    pub crt: u8,
}

/// Endereço completo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Endereco {
    pub logradouro: String,
    pub numero: String,
    pub complemento: Option<String>,
    pub bairro: String,
    pub cep: String,
    pub municipio: String,
    pub uf: String,
    pub pais: String,
    pub codigo_municipio: String,
}

/// Produto/serviço da NF-e
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Produto {
    pub codigo: String,
    pub descricao: String,
    pub ncm: String,
    pub cest: Option<String>,
    pub cfop: String,
    pub quantidade: f64,
    pub unidade: String,
    pub valor_unitario: f64,
    pub valor_total: f64,
    pub origem: u8,
}

/// Totais da NF-e
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Totais {
    pub valor_total_nota: f64,
    pub valor_icms: f64,
    pub valor_ipi: f64,
    pub valor_pis: f64,
    pub valor_cofins: f64,
    pub valor_frete: f64,
    pub valor_seguro: f64,
    pub valor_desconto: f64,
    pub valor_outras_despesas: f64,
}

/// Chave de acesso da NF-e (44 dígitos)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChaveAcesso {
    pub codigo_estado: String,
    pub ano_mes: String,
    pub cnpj: String,
    pub modelo: String,
    pub serie: String,
    pub numero: String,
    pub tipo_emissao: String,
    pub codigo_numerico: String,
    pub digito_verificador: String,
}

impl ChaveAcesso {
    /// Valida se a chave de acesso tem o formato correto
    pub fn validar(chave: &str) -> bool {
        let regex = regex::Regex::new(r"^\d{44}$").unwrap();
        regex.is_match(chave)
    }
    
    /// Formata a chave de acesso para exibição
    pub fn formatar(chave: &str) -> String {
        if chave.len() != 44 {
            return chave.to_string();
        }
        
        format!(
            "{}.{}.{}.{}.{}.{}.{}",
            &chave[0..2],
            &chave[2..6],
            &chave[6..20],
            &chave[20..22],
            &chave[22..25],
            &chave[25..34],
            &chave[34..44]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chave_acesso_validar() {
        assert!(ChaveAcesso::validar("42150899999999999999550010000000011234567890"));
        assert!(!ChaveAcesso::validar("123"));
        assert!(!ChaveAcesso::validar("4215089999999999999955001000000001123456789X"));
    }

    #[test]
    fn test_chave_acesso_formatar() {
        let chave = "42150899999999999999550010000000011234567890";
        let formatada = ChaveAcesso::formatar(chave);
        assert_eq!(formatada, "42.1508.99999999999999.55.001.000000001.1234567890");
    }
}

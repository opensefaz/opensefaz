//! Tipos e estruturas de dados para documentos fiscais

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Versao {
    #[serde(rename = "7.00")]
    V7_00,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoOperacao {
    #[serde(rename = "0")]
    Entrada,
    #[serde(rename = "1")]
    Saida,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modelo {
    #[serde(rename = "55")]
    NFe,
    #[serde(rename = "65")]
    NFCe,
}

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

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, Serialize, Deserialize)]
pub enum UfBrasil {
    AC, // Acre
    AL, // Alagoas
    AP, // Amapá
    AM, // Amazonas
    BA, // Bahia
    CE, // Ceará
    DF, // Distrito Federal
    ES, // Espírito Santo
    GO, // Goiás
    MA, // Maranhão
    MT, // Mato Grosso
    MS, // Mato Grosso do Sul
    MG, // Minas Gerais
    PA, // Pará
    PB, // Paraíba
    PR, // Paraná
    PE, // Pernambuco
    PI, // Piauí
    RJ, // Rio de Janeiro
    RN, // Rio Grande do Norte
    RS, // Rio Grande do Sul
    RO, // Rondônia
    RR, // Roraima
    SC, // Santa Catarina
    SP, // São Paulo
    SE, // Sergipe
    TO, // Tocantins
}

impl UfBrasil {
    pub fn sigla(&self) -> String {
        format!("{:?}", self)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<UfBrasil> {
        match s.to_uppercase().as_str() {
            "AC" => Some(UfBrasil::AC),
            "AL" => Some(UfBrasil::AL),
            "AP" => Some(UfBrasil::AP),
            "AM" => Some(UfBrasil::AM),
            "BA" => Some(UfBrasil::BA),
            "CE" => Some(UfBrasil::CE),
            "DF" => Some(UfBrasil::DF),
            "ES" => Some(UfBrasil::ES),
            "GO" => Some(UfBrasil::GO),
            "MA" => Some(UfBrasil::MA),
            "MT" => Some(UfBrasil::MT),
            "MS" => Some(UfBrasil::MS),
            "MG" => Some(UfBrasil::MG),
            "PA" => Some(UfBrasil::PA),
            "PB" => Some(UfBrasil::PB),
            "PR" => Some(UfBrasil::PR),
            "PE" => Some(UfBrasil::PE),
            "PI" => Some(UfBrasil::PI),
            "RJ" => Some(UfBrasil::RJ),
            "RN" => Some(UfBrasil::RN),
            "RS" => Some(UfBrasil::RS),
            "RO" => Some(UfBrasil::RO),
            "RR" => Some(UfBrasil::RR),
            "SC" => Some(UfBrasil::SC),
            "SP" => Some(UfBrasil::SP),
            "SE" => Some(UfBrasil::SE),
            "TO" => Some(UfBrasil::TO),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsultaResultado {
    pub ch_access: String,
    pub status: Status,
    pub protocolo: Option<String>,
    pub data_autorizacao: Option<DateTime<Utc>>,
    pub motivo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Emitente {
    pub cnpj: String,
    pub razao_social: String,
    pub nome_fantasia: Option<String>,
    pub inscricao_estadual: String,
    pub cnae: Option<String>,
    pub crt: u8,
}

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
    pub fn validar(chave: &str) -> bool {
        let regex = regex::Regex::new(r"^\d{44}$").unwrap();
        regex.is_match(chave)
    }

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
        assert!(ChaveAcesso::validar(
            "42150899999999999999550010000000011234567890"
        ));
        assert!(!ChaveAcesso::validar("123"));
    }

    #[test]
    fn test_chave_acesso_formatar() {
        let chave = "42150899999999999999550010000000011234567890";
        let formatada = ChaveAcesso::formatar(chave);
        assert_eq!(
            formatada,
            "42.1508.99999999999999.55.001.000000001.1234567890"
        );
    }
}

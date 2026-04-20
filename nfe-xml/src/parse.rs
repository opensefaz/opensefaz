//! XML parsing for NF-e documents

use nfe_core::error::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NfeProc {
    #[serde(rename = "NFe")]
    pub nfe: NFe,
    #[serde(rename = "protNFe")]
    pub prot_nfe: Option<ProtNFe>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NFe {
    #[serde(rename = "infNFe")]
    pub inf_nfe: InfNFe,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfNFe {
    #[serde(rename = "ide")]
    pub ide: Ide,
    #[serde(rename = "emit")]
    pub emit: Emit,
    #[serde(rename = "dest")]
    pub dest: Option<Dest>,
    #[serde(rename = "det")]
    pub det: Vec<Det>,
    #[serde(rename = "total")]
    pub total: Total,
    #[serde(rename = "transp")]
    pub transp: Option<Transp>,
    #[serde(rename = "pag")]
    pub pag: Option<Pag>,
    #[serde(rename = "infAdic")]
    pub inf_adic: Option<InfAdic>,
    #[serde(rename = "Id")]
    pub id: Option<String>,
    #[serde(rename = "versao")]
    pub versao: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ide {
    #[serde(rename = "cUF")]
    pub c_uf: u16,
    #[serde(rename = "cNF")]
    pub c_nf: String,
    #[serde(rename = "natOp")]
    pub nat_op: String,
    #[serde(rename = "mod")]
    pub modelo: String,
    #[serde(rename = "serie")]
    pub serie: u16,
    #[serde(rename = "nNF")]
    pub n_nf: u32,
    #[serde(rename = "dEmi")]
    pub d_emi: String,
    #[serde(rename = "dSaiEnt")]
    pub d_sai_ent: Option<String>,
    #[serde(rename = "tpNF")]
    pub tp_nf: String,
    #[serde(rename = "idDest")]
    pub id_dest: String,
    #[serde(rename = "cMunFG")]
    pub c_mun_fg: u32,
    #[serde(rename = "tpImp")]
    pub tp_imp: String,
    #[serde(rename = "tpEmis")]
    pub tp_emis: String,
    #[serde(rename = "cDV")]
    pub c_dv: u8,
    #[serde(rename = "tpAmb")]
    pub tp_amb: String,
    #[serde(rename = "finNFe")]
    pub fin_nfe: String,
    #[serde(rename = "indFinal")]
    pub ind_final: String,
    #[serde(rename = "indPres")]
    pub ind_pres: String,
    #[serde(rename = "procEmi")]
    pub proc_emi: String,
    #[serde(rename = "verProc")]
    pub ver_proc: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Emit {
    #[serde(rename = "CNPJ")]
    pub cnpj: Option<String>,
    #[serde(rename = "CPF")]
    pub cpf: Option<String>,
    #[serde(rename = "xNome")]
    pub x_nome: String,
    #[serde(rename = "xFant")]
    pub x_fant: Option<String>,
    #[serde(rename = "IE")]
    pub ie: String,
    #[serde(rename = "IEST")]
    pub iest: Option<String>,
    #[serde(rename = "CRT")]
    pub crt: String,
    #[serde(rename = "end")]
    pub end: Option<EnderEmit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnderEmit {
    #[serde(rename = "xLgr")]
    pub x_lgr: String,
    #[serde(rename = "nro")]
    pub nro: String,
    #[serde(rename = "xCpl")]
    pub x_cpl: Option<String>,
    #[serde(rename = "xBairro")]
    pub x_bairro: String,
    #[serde(rename = "cMun")]
    pub c_mun: u32,
    #[serde(rename = "xMun")]
    pub x_mun: String,
    #[serde(rename = "UF")]
    pub uf: String,
    #[serde(rename = "CEP")]
    pub cep: Option<String>,
    #[serde(rename = "cPais")]
    pub c_pais: Option<u16>,
    #[serde(rename = "xPais")]
    pub x_pais: Option<String>,
    #[serde(rename = "fone")]
    pub fone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dest {
    #[serde(rename = "CNPJ")]
    pub cnpj: Option<String>,
    #[serde(rename = "CPF")]
    pub cpf: Option<String>,
    #[serde(rename = "idEstrangeiro")]
    pub id_estrangeiro: Option<String>,
    #[serde(rename = "xNome")]
    pub x_nome: String,
    #[serde(rename = "indIEDest")]
    pub ind_ie_dest: Option<String>,
    #[serde(rename = "IE")]
    pub ie: Option<String>,
    #[serde(rename = "ISUF")]
    pub isuf: Option<String>,
    #[serde(rename = "email")]
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Det {
    #[serde(rename = "prod")]
    pub prod: Prod,
    #[serde(rename = "imposto")]
    pub imposto: Imposto,
    #[serde(rename = "infAdProd")]
    pub inf_ad_prod: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prod {
    #[serde(rename = "cProd")]
    pub c_prod: String,
    #[serde(rename = "cEAN")]
    pub c_ean: Option<String>,
    #[serde(rename = "xProd")]
    pub x_prod: String,
    #[serde(rename = "NCM")]
    pub ncm: String,
    #[serde(rename = "CFOP")]
    pub cfop: String,
    #[serde(rename = "uCom")]
    pub u_com: String,
    #[serde(rename = "qCom")]
    pub q_com: f64,
    #[serde(rename = "vUnCom")]
    pub v_un_com: f64,
    #[serde(rename = "vProd")]
    pub v_prod: f64,
    #[serde(rename = "cEANTrib")]
    pub c_ean_trib: Option<String>,
    #[serde(rename = "uTrib")]
    pub u_trib: String,
    #[serde(rename = "qTrib")]
    pub q_trib: f64,
    #[serde(rename = "vUnTrib")]
    pub v_un_trib: f64,
    #[serde(rename = "vFrete")]
    pub v_frete: Option<f64>,
    #[serde(rename = "vSeg")]
    pub v_seg: Option<f64>,
    #[serde(rename = "vDesc")]
    pub v_desc: Option<f64>,
    #[serde(rename = "vOutro")]
    pub v_outro: Option<f64>,
    #[serde(rename = "indTot")]
    pub ind_tot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Imposto {
    #[serde(rename = "ICMS")]
    pub icms: String,
    #[serde(rename = "IPI")]
    pub ipi: Option<Ipi>,
    #[serde(rename = "PIS")]
    pub pis: String,
    #[serde(rename = "COFINS")]
    pub cofins: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ipi {
    #[serde(rename = "cEnq")]
    pub c_enq: String,
    #[serde(rename = "IPITrib")]
    pub ipi_trib: Option<IpiTrib>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpiTrib {
    #[serde(rename = "CST")]
    pub cst: String,
    #[serde(rename = "vBC")]
    pub v_bc: f64,
    #[serde(rename = "pIPI")]
    pub p_ipi: f64,
    #[serde(rename = "vIPI")]
    pub v_ipi: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Total {
    #[serde(rename = "ICMSTot")]
    pub icms_tot: ICMSTot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ICMSTot {
    #[serde(rename = "vBC")]
    pub v_bc: f64,
    #[serde(rename = "vICMS")]
    pub v_icms: f64,
    #[serde(rename = "vICMSDeson")]
    pub v_icms_deson: Option<f64>,
    #[serde(rename = "vFCP")]
    pub v_fcp: Option<f64>,
    #[serde(rename = "vBCST")]
    pub v_bcst: Option<f64>,
    #[serde(rename = "vST")]
    pub v_st: Option<f64>,
    #[serde(rename = "vFCPST")]
    pub v_fcp_st: Option<f64>,
    #[serde(rename = "vFCPSTRet")]
    pub v_fcp_st_ret: Option<f64>,
    #[serde(rename = "vProd")]
    pub v_prod: f64,
    #[serde(rename = "vFrete")]
    pub v_frete: f64,
    #[serde(rename = "vSeg")]
    pub v_seg: f64,
    #[serde(rename = "vDesc")]
    pub v_desc: f64,
    #[serde(rename = "vII")]
    pub v_ii: Option<f64>,
    #[serde(rename = "vIPI")]
    pub v_ipi: f64,
    #[serde(rename = "vICMSTotal")]
    pub v_icms_total: f64,
    #[serde(rename = "vTotTrib")]
    pub v_tot_trib: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transp {
    #[serde(rename = "modFrete")]
    pub mod_frete: String,
    #[serde(rename = "Transporta")]
    pub transporta: Option<Transporta>,
    #[serde(rename = "veicTransp")]
    pub veic_transp: Option<VeicTransp>,
    #[serde(rename = "vol")]
    pub vol: Option<Vec<Vol>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transporta {
    #[serde(rename = "CNPJ")]
    pub cnpj: Option<String>,
    #[serde(rename = "CPF")]
    pub cpf: Option<String>,
    #[serde(rename = "xNome")]
    pub x_nome: Option<String>,
    #[serde(rename = "IE")]
    pub ie: Option<String>,
    #[serde(rename = "xEnder")]
    pub x_ender: Option<String>,
    #[serde(rename = "xMun")]
    pub x_mun: Option<String>,
    #[serde(rename = "UF")]
    pub uf: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VeicTransp {
    #[serde(rename = "placa")]
    pub placa: Option<String>,
    #[serde(rename = "UF")]
    pub uf: Option<String>,
    #[serde(rename = "RNTC")]
    pub rntc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vol {
    #[serde(rename = "qVol")]
    pub q_vol: Option<u32>,
    #[serde(rename = "esp")]
    pub esp: Option<String>,
    #[serde(rename = "marca")]
    pub marca: Option<String>,
    #[serde(rename = "nVol")]
    pub n_vol: Option<String>,
    #[serde(rename = "pesoL")]
    pub peso_l: Option<f64>,
    #[serde(rename = "pesoB")]
    pub peso_b: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pag {
    #[serde(rename = "detPag")]
    pub det_pag: Vec<DetPag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetPag {
    #[serde(rename = "tPag")]
    pub t_pag: String,
    #[serde(rename = "vPag")]
    pub v_pag: Option<f64>,
    #[serde(rename = "card")]
    pub card: Option<Card>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    #[serde(rename = "tpIntegra")]
    pub tp_integra: Option<String>,
    #[serde(rename = "CNPJ")]
    pub cnpj: Option<String>,
    #[serde(rename = "tBand")]
    pub t_band: Option<String>,
    #[serde(rename = "cAut")]
    pub c_aut: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfAdic {
    #[serde(rename = "infCpl")]
    pub inf_cpl: Option<String>,
    #[serde(rename = "infAdFisco")]
    pub inf_ad_fisco: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtNFe {
    #[serde(rename = "infProt")]
    pub inf_prot: InfProt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfProt {
    #[serde(rename = "tpAmb")]
    pub tp_amb: String,
    #[serde(rename = "verAplic")]
    pub ver_aplic: String,
    #[serde(rename = "chNFe")]
    pub ch_nfe: String,
    #[serde(rename = "dhRecbto")]
    pub dh_recbto: String,
    #[serde(rename = "nProt")]
    pub n_prot: String,
    #[serde(rename = "digVal")]
    pub dig_val: String,
    #[serde(rename = "cStat")]
    pub c_stat: u16,
    #[serde(rename = "xMotivo")]
    pub x_motivo: String,
}

pub fn parse_nfe_xml(xml: &str) -> Result<NFe> {
    serde_xml_rs::de::from_str(xml)
        .map_err(|e| Error::Xml(format!("Falha ao parsear XML: {}", e)))
}

pub fn parse_nfe_proc(xml: &str) -> Result<NfeProc> {
    serde_xml_rs::de::from_str(xml)
        .map_err(|e| Error::Xml(format!("Falha ao parsear XML: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_xml() {
        let result = parse_nfe_xml("");
        assert!(result.is_err());
    }
}
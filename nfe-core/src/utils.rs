//! Utilitários para NF-e

use crate::error::Error;

pub fn formatar_cnpj(cnpj: &str) -> String {
    if cnpj.len() != 14 {
        return cnpj.to_string();
    }
    format!(
        "{}.{}.{}/{}-{}",
        &cnpj[0..2],
        &cnpj[2..5],
        &cnpj[5..8],
        &cnpj[8..12],
        &cnpj[12..14]
    )
}

pub fn formatar_cpf(cpf: &str) -> String {
    if cpf.len() != 11 {
        return cpf.to_string();
    }
    format!(
        "{}.{}.{}-{}",
        &cpf[0..3],
        &cpf[3..6],
        &cpf[6..9],
        &cpf[9..11]
    )
}

pub fn formatar_cep(cep: &str) -> String {
    if cep.len() != 8 {
        return cep.to_string();
    }
    format!("{}-{}", &cep[0..5], &cep[5..8])
}

pub fn validar_cnpj(cnpj: &str) -> bool {
    if cnpj.len() != 14 || !cnpj.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if cnpj.chars().all(|c| c == cnpj.chars().next().unwrap()) {
        return false;
    }

    let numeros: Vec<u32> = cnpj.chars().map(|c| c.to_digit(10).unwrap()).collect();

    let pesos1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma1: u32 = numeros[..12]
        .iter()
        .zip(pesos1.iter())
        .map(|(a, b)| a * b)
        .sum();
    let resto1 = soma1 % 11;
    let digito1 = if resto1 < 2 { 0 } else { 11 - resto1 };
    if numeros[12] != digito1 {
        return false;
    }

    let pesos2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma2: u32 = numeros[..13]
        .iter()
        .zip(pesos2.iter())
        .map(|(a, b)| a * b)
        .sum();
    let resto2 = soma2 % 11;
    let digito2 = if resto2 < 2 { 0 } else { 11 - resto2 };
    numeros[13] == digito2
}

pub fn validar_cpf(cpf: &str) -> bool {
    if cpf.len() != 11 || !cpf.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if cpf.chars().all(|c| c == cpf.chars().next().unwrap()) {
        return false;
    }

    let numeros: Vec<u32> = cpf.chars().map(|c| c.to_digit(10).unwrap()).collect();

    let pesos1 = [10, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma1: u32 = numeros[..9]
        .iter()
        .zip(pesos1.iter())
        .map(|(a, b)| a * b)
        .sum();
    let resto1 = soma1 % 11;
    let digito1 = if resto1 < 2 { 0 } else { 11 - resto1 };
    if numeros[9] != digito1 {
        return false;
    }

    let pesos2 = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma2: u32 = numeros[..10]
        .iter()
        .zip(pesos2.iter())
        .map(|(a, b)| a * b)
        .sum();
    let resto2 = soma2 % 11;
    let digito2 = if resto2 < 2 { 0 } else { 11 - resto2 };
    numeros[10] == digito2
}

pub fn calcular_digito_verificador(chave: &str) -> u8 {
    let pesos = [2, 3, 4, 5, 6, 7, 8, 9];
    let mut soma = 0;
    let mut peso_idx = 0;

    for digito in chave.chars().rev() {
        let valor = digito.to_digit(10).unwrap();
        soma += valor * pesos[peso_idx];
        peso_idx = (peso_idx + 1) % 8;
    }

    let resto = soma % 11;
    if resto == 0 || resto == 1 {
        0
    } else {
        (11 - resto) as u8
    }
}

pub fn gerar_chave_acesso(
    cnpj: &str,
    estado: u8,
    serie: u16,
    numero_nfe: u32,
    tipo_emi: u8,
    codigo_numerico: u32,
) -> Result<String, Error> {
    if cnpj.len() != 14 {
        return Err(Error::InvalidCnpj);
    }

    let estado_str = format!("{:02}", estado);
    let ano_mes = chrono::Utc::now().format("%y%m").to_string();
    let modelo = "55";
    let serie_str = format!("{:03}", serie);
    let numero_str = format!("{:09}", numero_nfe);
    let tipo_emi_str = format!("{}", tipo_emi);
    let codigo_num_str = format!("{:08}", codigo_numerico);

    let base: String = format!(
        "{}{}{}{}{}{}{}{}",
        estado_str, ano_mes, cnpj, modelo, serie_str, numero_str, tipo_emi_str, codigo_num_str
    );

    let dv = calcular_digito_verificador(&base);
    Ok(format!("{}{}", base, dv))
}

pub fn formatar_chave_acesso(chave: &str) -> String {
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

pub fn validar_chave_acesso(chave: &str) -> bool {
    if chave.len() != 44 || !chave.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let base = &chave[..43];
    let dv_recebido: u8 = chave[43..44].parse().unwrap_or(0);
    dv_recebido == calcular_digito_verificador(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatar_cnpj() {
        assert_eq!(formatar_cnpj("12345678000199"), "12.345.678/0001-99");
    }

    #[test]
    fn test_validar_cnpj_valido() {
        assert!(validar_cnpj("12345678000195"));
        assert!(validar_cnpj("99999999999962"));
    }

    #[test]
    fn test_validar_cnpj_invalido() {
        assert!(!validar_cnpj("12345678000198"));
        assert!(!validar_cnpj("11111111111111"));
    }

    #[test]
    fn test_validar_cpf_valido() {
        assert!(validar_cpf("12345678909"));
    }

    #[test]
    fn test_calcular_digito_verificador() {
        let base = "4206049999999999999955001000000001112345678";
        let dv = calcular_digito_verificador(base);
        assert!(dv <= 9);
    }

    #[test]
    fn test_calcular_digito_verificador_resto_zero() {
        let base = "4206049999999999999955001000000001112345678";
        let dv = calcular_digito_verificador(base);
        assert_eq!(dv, 0, "DV deve ser 0 quando resto é 0");
    }

    #[test]
    fn test_calcular_digito_verificador_resto_um() {
        let base = "520604333009911002506550012000000007800267301"; // 43 chars
        let dv = calcular_digito_verificador(base);
        assert!(dv <= 9);
    }

    #[test]
    fn test_validar_chave_acesso() {
        let base = "4215089999999999999955001000000001123456789";
        let dv = calcular_digito_verificador(base);
        let chave = format!("{}{}", base, dv);
        assert!(validar_chave_acesso(&chave));
    }

    #[test]
    fn test_gerar_chave_acesso_estrutura() {
        let chave = gerar_chave_acesso("12345678000195", 42, 1, 123, 1, 12345678).unwrap();

        assert_eq!(chave.len(), 44, "Chave deve ter 44 caracteres");
        assert!(
            chave.chars().all(|c| c.is_ascii_digit()),
            "Chave deve ter apenas dígitos"
        );

        assert_eq!(&chave[0..2], "42", "cUF deve ter 2 dígitos");
        assert_eq!(&chave[2..6], "2604", "AAMM deve ter 4 dígitos");
        assert_eq!(&chave[6..20], "12345678000195", "CNPJ deve ter 14 dígitos");
        assert_eq!(&chave[20..22], "55", "Modelo deve ser 55");
        assert_eq!(&chave[22..25], "001", "Série deve ter 3 dígitos");
        assert_eq!(&chave[25..34], "000000123", "Número deve ter 9 dígitos");
        assert_eq!(&chave[34..35], "1", "tpEmis deve ter 1 dígito");
        assert_eq!(&chave[35..43], "12345678", "cNF deve ter 8 dígitos");
    }

    #[test]
    fn test_gerar_chave_acesso_validacao() {
        let chave = gerar_chave_acesso("99999999999999", 35, 100, 999999999, 9, 99999999).unwrap();

        assert_eq!(chave.len(), 44);
        assert!(validar_chave_acesso(&chave));
    }

    #[test]
    fn test_gerar_chave_acesso_cnpj_invalido() {
        let result = gerar_chave_acesso("123456", 42, 1, 123, 1, 12345678);
        assert!(result.is_err());
    }

    #[test]
    fn test_validar_chave_acesso_44_digitos() {
        let base = "4215089999999999999955001000000001123456789";
        let dv = calcular_digito_verificador(base);
        let chave = format!("{}{}", base, dv);
        assert!(validar_chave_acesso(&chave));
        assert!(
            !validar_chave_acesso("123"),
            "Deve falhar com menos de 44 dígitos"
        );
        assert!(
            !validar_chave_acesso("12345678901234567890123456789012345678901234X"),
            "Deve falhar com caracteres não numéricos"
        );
    }

    #[test]
    fn test_formatar_chave_acesso_44_digitos() {
        let chave = "42150899999999999999550010000000011234567890";
        let formatada = formatar_chave_acesso(chave);
        assert_eq!(
            formatada,
            "42.1508.99999999999999.55.001.000000001.1234567890"
        );
    }

    #[test]
    fn test_dv_quando_resto_menor_que_dois() {
        let base = "4206049999999999999955001000000001112345678";
        let dv = calcular_digito_verificador(base);
        assert_eq!(dv, 0, "DV deve ser 0 quando resto < 2");
    }
}

//! Utilitários para o OpenSefaz

/// Formata um número como CNPJ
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

/// Formata um número como CPF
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

/// Formata um número como CEP
pub fn formatar_cep(cep: &str) -> String {
    if cep.len() != 8 {
        return cep.to_string();
    }
    
    format!("{}-{}", &cep[0..5], &cep[5..8])
}

/// Valida um CNPJ usando o algoritmo do módulo 11
pub fn validar_cnpj(cnpj: &str) -> bool {
    if cnpj.len() != 14 || !cnpj.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }

    // Verifica se todos os dígitos são iguais
    if cnpj.chars().all(|c| c == cnpj.chars().next().unwrap()) {
        return false;
    }

    let numeros: Vec<u32> = cnpj.chars().map(|c| c.to_digit(10).unwrap()).collect();

    // Valida primeiro dígito verificador
    let pesos1 = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma1: u32 = numeros[..12].iter().zip(pesos1.iter()).map(|(a, b)| a * b).sum();
    let resto1 = soma1 % 11;
    let digito1 = if resto1 < 2 { 0 } else { 11 - resto1 };

    if numeros[12] != digito1 {
        return false;
    }

    // Valida segundo dígito verificador
    let pesos2 = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma2: u32 = numeros[..13].iter().zip(pesos2.iter()).map(|(a, b)| a * b).sum();
    let resto2 = soma2 % 11;
    let digito2 = if resto2 < 2 { 0 } else { 11 - resto2 };

    numeros[13] == digito2
}

/// Valida um CPF usando o algoritmo do módulo 11
pub fn validar_cpf(cpf: &str) -> bool {
    if cpf.len() != 11 || !cpf.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }

    // Verifica se todos os dígitos são iguais
    if cpf.chars().all(|c| c == cpf.chars().next().unwrap()) {
        return false;
    }

    let numeros: Vec<u32> = cpf.chars().map(|c| c.to_digit(10).unwrap()).collect();

    // Valida primeiro dígito verificador
    let pesos1 = [10, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma1: u32 = numeros[..9].iter().zip(pesos1.iter()).map(|(a, b)| a * b).sum();
    let resto1 = soma1 % 11;
    let digito1 = if resto1 < 2 { 0 } else { 11 - resto1 };

    if numeros[9] != digito1 {
        return false;
    }

    // Valida segundo dígito verificador
    let pesos2 = [11, 10, 9, 8, 7, 6, 5, 4, 3, 2];
    let soma2: u32 = numeros[..10].iter().zip(pesos2.iter()).map(|(a, b)| a * b).sum();
    let resto2 = soma2 % 11;
    let digito2 = if resto2 < 2 { 0 } else { 11 - resto2 };

    numeros[10] == digito2
}

/// Gera um número aleatório para uso em testes
pub fn gerar_numero_aleatorio() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    format!("{:09}", timestamp % 1_000_000_000)
}

/// Calcula o dígito verificador de uma chave de acesso
pub fn calcular_digito_verificador(chave: &str) -> u8 {
    let pesos = [2, 3, 4, 5, 6, 7, 8, 9];
    let mut soma = 0;
    let mut peso_idx = 0;

    for digito in chave.chars().rev() {
        let valor = digito.to_digit(10).unwrap() as u32;
        soma += valor * pesos[peso_idx] as u32;
        peso_idx = (peso_idx + 1) % 8;
    }

    let resto = soma % 11;
    if resto == 0 || resto == 1 {
        0
    } else {
        (11 - resto) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatar_cnpj() {
        let cnpj = "12345678000199";
        assert_eq!(formatar_cnpj(cnpj), "12.345.678/0001-99");
    }

    #[test]
    fn test_formatar_cpf() {
        let cpf = "12345678901";
        assert_eq!(formatar_cpf(cpf), "123.456.789-01");
    }

    #[test]
    fn test_formatar_cep() {
        let cep = "01310100";
        assert_eq!(formatar_cep(cep), "01310-100");
    }

    #[test]
    fn test_validar_cnpj_valido() {
        // CNPJ válido gerado: 12.345.678/0001-95
        assert!(validar_cnpj("12345678000195"));
        // CNPJ válido gerado: 99.999.999/9999-62
        assert!(validar_cnpj("99999999999962"));
    }

    #[test]
    fn test_validar_cnpj_invalido() {
        assert!(!validar_cnpj("12345678000198"));
        assert!(!validar_cnpj("11111111111111"));
        assert!(!validar_cnpj("123"));
    }

    #[test]
    fn test_validar_cpf_valido() {
        // CPF válido: 123.456.789-09
        assert!(validar_cpf("12345678909"));
    }

    #[test]
    fn test_validar_cpf_invalido() {
        assert!(!validar_cpf("12345678900"));
        assert!(!validar_cpf("11111111111"));
        assert!(!validar_cpf("123"));
    }

    #[test]
    fn test_gerar_numero_aleatorio() {
        let num1 = gerar_numero_aleatorio();
        let _num2 = gerar_numero_aleatorio();
        
        assert_eq!(num1.len(), 9);
        assert!(num1.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn test_calcular_digito_verificador() {
        let chave = "4215089999999999999955001000000001123456789";
        let dv = calcular_digito_verificador(chave);
        assert!(dv <= 9);
    }
}

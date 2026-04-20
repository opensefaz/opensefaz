use opensefaz_rs::utils;

fn main() {
    println!("=== Validação de CNPJ/CPF ===\n");

    let cnpj_valido = "12345678000195";
    let cnpj_invalido = "12345678000196";
    let cpf_valido = "12345678909";
    let cpf_invalido = "12345678900";

    println!("CNPJ válido:   {} -> {}", cnpj_valido, utils::validar_cnpj(cnpj_valido));
    println!("CNPJ inválido: {} -> {}", cnpj_invalido, utils::validar_cnpj(cnpj_invalido));
    println!("CPF válido:    {} -> {}", cpf_valido, utils::validar_cpf(cpf_valido));
    println!("CPF inválido:  {} -> {}", cpf_invalido, utils::validar_cpf(cpf_invalido));

    println!("\n=== Formatação ===\n");
    println!("CNPJ formatado: {}", utils::formatar_cnpj(cnpj_valido));
    println!("CPF formatado:  {}", utils::formatar_cpf(cpf_valido));
}
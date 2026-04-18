/// Exemplo de validação de documentos e utilitários
/// 
/// Para executar:
/// cargo run --example validacao_documentos

use opensefaz_rs::utils;

fn main() {
    println!("🔧 OpenSefaz - Validação de Documentos\n");

    // Testar validação de CNPJ
    println!("📋 Validação de CNPJ:");
    let cnpjs = vec![
        ("12345678000195", true),  // CNPJ válido
        ("99999999999962", true),  // CNPJ válido
        ("11111111111111", false), // Todos dígitos iguais
        ("12345678000198", false), // DV incorreto
    ];

    for (cnpj, esperado) in cnpjs {
        let valido = utils::validar_cnpj(cnpj);
        let status = if valido == esperado { "✅" } else { "❌" };
        println!("   {} {} - Válido: {} (esperado: {})", 
            status, 
            utils::formatar_cnpj(cnpj), 
            valido,
            esperado
        );
    }

    // Testar validação de CPF
    println!("\n📋 Validação de CPF:");
    let cpfs = vec![
        ("12345678909", true),  // CPF válido
        ("11111111111", false), // Todos dígitos iguais
        ("12345678900", false), // DV incorreto
    ];

    for (cpf, esperado) in cpfs {
        let valido = utils::validar_cpf(cpf);
        let status = if valido == esperado { "✅" } else { "❌" };
        println!("   {} {} - Válido: {} (esperado: {})", 
            status, 
            utils::formatar_cpf(cpf), 
            valido,
            esperado
        );
    }

    // Testar formatação de CEP
    println!("\n📋 Formatação de CEP:");
    let ceps = vec![
        "01310100",
        "20040020",
        "80010000",
    ];

    for cep in ceps {
        println!("   {} -> {}", cep, utils::formatar_cep(cep));
    }

    // Testar chave de acesso
    println!("\n📋 Chave de Acesso:");
    let chave = "42150899999999999999550010000000011234567890";
    println!("   Chave: {}", utils::gerar_numero_aleatorio());
    println!("   Formatada: {}", opensefaz_rs::types::ChaveAcesso::formatar(chave));
    println!("   Válida: {}", opensefaz_rs::types::ChaveAcesso::validar(chave));

    // Calcular dígito verificador
    println!("\n📋 Dígito Verificador:");
    let chave_sem_dv = "4215089999999999999955001000000001123456789";
    let dv = utils::calcular_digito_verificador(chave_sem_dv);
    println!("   Chave base: {}", chave_sem_dv);
    println!("   DV calculado: {}", dv);
    println!("   Chave completa: {}{}", chave_sem_dv, dv);

    println!("\n✨ Validação concluída!");
}

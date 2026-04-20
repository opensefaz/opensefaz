use opensefaz_rs::types::ChaveAcesso;
use opensefaz_rs::utils;

fn main() {
    println!("=== Geração de Chave de Acesso ===\n");

    let cnpj = "12345678000195";
    let estado = 42;
    let serie = 1;
    let numero_nfe = 12345;
    let tipo_emi = 1;
    let codigo_numerico = 12345678;

    match utils::gerar_chave_acesso(cnpj, estado, serie, numero_nfe, tipo_emi, codigo_numerico) {
        Ok(chave) => {
            println!("Chave gerada: {}", chave);
            println!("Chave formatada: {}", utils::formatar_chave_acesso(&chave));
            println!("Validade: {}", utils::validar_chave_acesso(&chave));
        }
        Err(e) => eprintln!("Erro ao gerar chave: {}", e),
    }
}
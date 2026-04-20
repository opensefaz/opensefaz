use opensefaz_rs::{Certificado, Config, Ambiente};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Carregamento de Certificado ===\n");

    let cert_pem = include_str!("../test_data/cert.pem");

    match Certificado::from_pem_str(cert_pem, "senha") {
        Ok(cert) => {
            println!("Certificado carregado com sucesso!");
            println!("Subject: {}", cert.subject());
            println!("Validade: {} até {}",
                     cert.nao_before().format("%Y-%m-%d"),
                     cert.nao_after().format("%Y-%m-%d"));
        }
        Err(e) => eprintln!("Erro ao carregar certificado: {}", e),
    }

    let config = Config::new(
        "12345678000195".into(),
        "SP".into(),
        Ambiente::Homologacao,
    );
    println!("\nConfiguração criada: {:?}", config);

    Ok(())
}
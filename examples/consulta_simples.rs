/// Exemplo básico de consulta de NF-e
/// 
/// Para executar:
/// cargo run --example consulta_simples

use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Inicializar logging
    env_logger::init();

    println!("🚀 OpenSefaz - Exemplo de Consulta NF-e\n");

    // Configurar cliente para homologação
    let config = Config::new(
        "99999999999999".to_string(), // CNPJ fictício
        "SP".to_string(),
        Ambiente::Homologacao,
    );

    println!("📋 Configuração:");
    println!("   CNPJ: {}", config.cnpj);
    println!("   UF: {}", config.uf);
    println!("   Ambiente: {:?}\n", config.ambiente);

    // Em produção, carregar certificado real
    // let certificado = Certificado::from_pem_file("./cert.pem", "senha")?;
    
    // Para exemplo, vamos criar um certificado mock
    let cert_mock = "-----BEGIN CERTIFICATE-----
MIICajCCAdOgAwIBAgIJAKL0UG+mRKSzMA0GCSqGSIb3DQEBCwUAMBExDzANBgNV
BAMMBnRlc3RjYTAeFw0yNDAxMDEwMDAwMDBaFw0yNTAxMDEwMDAwMDBaMBExDzAN
BgNVBAMMBnRlc3RjYTCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBAL3a
-----END CERTIFICATE-----
-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQC92g==
-----END PRIVATE KEY-----";

    let certificado = Certificado::from_pem_str(cert_mock, "senha123")?;
    
    println!("✅ Certificado carregado:");
    println!("   Proprietário: {}", certificado.proprietario);
    println!("   Válido até: {:?}\n", certificado.validade_fim);

    // Criar cliente
    let client = NfeClient::new(config, certificado)?;
    
    println!("🔌 Cliente criado com sucesso!\n");

    // Consultar NF-e
    let chave = "42150899999999999999550010000000011234567890";
    println!("🔍 Consultando NF-e...");
    println!("   Chave: {}", opensefaz_rs::types::ChaveAcesso::formatar(chave));
    
    match client.consultar_por_chave(chave).await {
        Ok(resultado) => {
            println!("\n✅ Resultado:");
            println!("   Status: {:?}", resultado.status);
            println!("   Protocolo: {:?}", resultado.protocolo);
            println!("   Motivo: {}", resultado.motivo);
            if let Some(data) = resultado.data_autorizacao {
                println!("   Data Autorização: {}", data);
            }
        }
        Err(e) => {
            println!("\n❌ Erro na consulta: {}", e);
        }
    }

    // Consultar status do serviço
    println!("\n📡 Verificando status do serviço...");
    match client.consultar_status_servico().await {
        Ok(status) => {
            if status {
                println!("   ✅ Serviço online");
            } else {
                println!("   ❌ Serviço offline");
            }
        }
        Err(e) => {
            println!("   ❌ Erro: {}", e);
        }
    }

    println!("\n✨ Exemplo concluído!");
    
    Ok(())
}

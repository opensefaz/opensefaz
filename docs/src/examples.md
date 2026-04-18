# Exemplos Práticos

Este capítulo apresenta exemplos completos de casos de uso reais.

## Exemplo 1: Validação Rápida de Documentos

```rust
use opensefaz_rs::utils;

fn main() {
    println!("=== Validação de Documentos ===\n");
    
    // Validar CNPJ
    let cnpjs = vec![
        "12345678000195",
        "99999999999962",
        "11111111111111",
    ];
    
    println!("CNPJs:");
    for cnpj in cnpjs {
        if utils::validar_cnpj(cnpj) {
            println!("  ✅ {} - Válido", utils::formatar_cnpj(cnpj));
        } else {
            println!("  ❌ {} - Inválido", utils::formatar_cnpj(cnpj));
        }
    }
    
    // Validar CPF
    let cpfs = vec![
        "12345678909",
        "11111111111",
    ];
    
    println!("\nCPFs:");
    for cpf in cpfs {
        if utils::validar_cpf(cpf) {
            println!("  ✅ {} - Válido", utils::formatar_cpf(cpf));
        } else {
            println!("  ❌ {} - Inválido", utils::formatar_cpf(cpf));
        }
    }
    
    // Validar Chave de Acesso
    let chave = "42150899999999999999550010000000011234567890";
    println!("\nChave de Acesso:");
    if opensefaz_rs::types::ChaveAcesso::validar(chave) {
        println!("  ✅ {}", opensefaz_rs::types::ChaveAcesso::formatar(chave));
    } else {
        println!("  ❌ Chave inválida");
    }
}
```

## Exemplo 2: Sistema de Consultas Múltiplas

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};
use std::sync::Arc;
use tokio::task;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configurar cliente
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("cert.pem", "senha")?;
    let client = Arc::new(NfeClient::new(config, certificado)?);
    
    // Lista de chaves para consultar
    let chaves = vec![
        "42150899999999999999550010000000011234567890",
        "42150899999999999999550010000000011234567891",
        "42150899999999999999550010000000011234567892",
        "42150899999999999999550010000000011234567893",
    ];
    
    println!("📋 Consultando {} NF-es...\n", chaves.len());
    
    // Criar tasks para consulta paralela
    let mut tasks = Vec::new();
    
    for chave in chaves {
        let client_clone = Arc::clone(&client);
        
        let task = task::spawn(async move {
            let resultado = client_clone.consultar_por_chave(chave).await;
            (chave, resultado)
        });
        
        tasks.push(task);
    }
    
    // Aguardar todas as consultas
    for task in tasks {
        let (chave, resultado) = task.await?;
        
        match resultado {
            Ok(r) => {
                println!("✅ {}", chave);
                println!("   Status: {:?}", r.status);
                println!("   Motivo: {}", r.motivo);
                if let Some(protocolo) = r.protocolo {
                    println!("   Protocolo: {}", protocolo);
                }
            }
            Err(e) => {
                println!("❌ {}", chave);
                println!("   Erro: {}", e);
            }
        }
        println!();
    }
    
    Ok(())
}
```

## Exemplo 3: Monitor de Status da SEFAZ

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};
use tokio::time::{self, Duration};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;
    
    println!("📡 Monitor de Status da SEFAZ\n");
    println!("Pressione Ctrl+C para parar\n");
    
    let mut intervalo = time::interval(Duration::from_secs(30));
    
    loop {
        intervalo.tick().await;
        
        let horario = chrono::Local::now().format("%H:%M:%S");
        
        match client.consultar_status_servico().await {
            Ok(online) => {
                if online {
                    println!("[{}] ✅ SEFAZ Online", horario);
                } else {
                    println!("[{}] ❌ SEFAZ Offline", horario);
                }
            }
            Err(e) => {
                println!("[{}] ⚠️ Erro: {}", horario, e);
            }
        }
    }
}
```

## Exemplo 4: Validador de Lote de CNPJs

```rust
use opensefaz_rs::utils;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arquivo = "cnpjs.txt";
    let file = File::open(arquivo)?;
    let reader = BufReader::new(file);
    
    let mut validos = 0;
    let mut invalidos = 0;
    
    println!("=== Validação em Lote de CNPJs ===\n");
    
    for linha in reader.lines() {
        let cnpj = linha?.trim().to_string();
        
        if cnpj.is_empty() || cnpj.starts_with('#') {
            continue; // Pular linhas vazias ou comentários
        }
        
        if utils::validar_cnpj(&cnpj) {
            println!("✅ {}", utils::formatar_cnpj(&cnpj));
            validos += 1;
        } else {
            println!("❌ {}", utils::formatar_cnpj(&cnpj));
            invalidos += 1;
        }
    }
    
    println!("\n=== Resumo ===");
    println!("Total: {}", validos + invalidos);
    println!("Válidos: {}", validos);
    println!("Inválidos: {}", invalidos);
    
    Ok(())
}
```

## Exemplo 5: Gerador de Chaves de Acesso

```rust
use opensefaz_rs::{utils, types::ChaveAcesso};
use chrono::Utc;

fn gerar_chave_acesso(
    estado: &str,
    cnpj: &str,
    modelo: &str,
    serie: &str,
    numero: &str,
) -> String {
    let data = Utc::now();
    let ano_mes = data.format("%y%m").to_string();
    let tipo_emissao = "1"; // Normal
    
    let codigo_numerico = utils::gerar_numero_aleatorio();
    
    let chave_base = format!(
        "{}{}{}{}{}{}{}",
        estado,
        ano_mes,
        cnpj,
        modelo,
        serie,
        numero,
        tipo_emissao,
    );
    
    let dv = utils::calcular_digito_verificador(&chave_base);
    let chave_completa = format!("{}{}", chave_base, dv);
    
    chave_completa
}

fn main() {
    println!("=== Gerador de Chaves de Acesso ===\n");
    
    let estado = "42"; // Santa Catarina
    let cnpj = "99999999999999";
    let modelo = "55"; // NF-e
    let serie = "001";
    let numero = "000000001";
    
    for i in 1..=5 {
        let numero = format!("{:09}", i);
        let chave = gerar_chave_acesso(estado, cnpj, modelo, serie, &numero);
        
        println!("NF-e {:09}", i);
        println!("  Chave: {}", ChaveAcesso::formatar(&chave));
        println!("  Válida: {}", ChaveAcesso::validar(&chave));
        println!();
    }
}
```

## Exemplo 6: Sistema de Retry com Backoff Exponencial

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente, Error};
use tokio::time::{self, Duration};

async fn consultar_com_retry(
    client: &NfeClient,
    chave: &str,
    max_tentativas: u32,
) -> Result<(), Error> {
    let mut tentativa = 1;
    let mut delay = Duration::from_secs(1);
    
    loop {
        println!("🔄 Tentativa {} de {}", tentativa, max_tentativas);
        
        match client.consultar_por_chave(chave).await {
            Ok(resultado) => {
                println!("✅ Sucesso!");
                println!("   Status: {:?}", resultado.status);
                return Ok(());
            }
            Err(Error::Comunicacao(_)) if tentativa < max_tentativas => {
                println!("⏳ Erro de comunicação, tentando novamente em {:?}...", delay);
                time::sleep(delay).await;
                
                tentativa += 1;
                delay *= 2; // Backoff exponencial
            }
            Err(e) => {
                return Err(e);
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;
    
    let chave = "42150899999999999999550010000000011234567890";
    
    match consultar_com_retry(&client, chave, 5).await {
        Ok(_) => println!("Consulta concluída com sucesso!"),
        Err(e) => eprintln!("Falha após todas tentativas: {}", e),
    }
    
    Ok(())
}
```

## Exemplo 7: Exportador de Resultados para CSV

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente, types::Status};
use std::fs::File;
use std::io::Write;

struct ResultadoCSV {
    chave: String,
    status: String,
    protocolo: String,
    motivo: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;
    
    let chaves = vec![
        "42150899999999999999550010000000011234567890",
        "42150899999999999999550010000000011234567891",
    ];
    
    let mut resultados = Vec::new();
    
    // Consultar todas as chaves
    for chave in &chaves {
        match client.consultar_por_chave(chave).await {
            Ok(r) => {
                resultados.push(ResultadoCSV {
                    chave: chave.to_string(),
                    status: format!("{:?}", r.status),
                    protocolo: r.protocolo.unwrap_or_default(),
                    motivo: r.motivo,
                });
            }
            Err(e) => {
                resultados.push(ResultadoCSV {
                    chave: chave.to_string(),
                    status: "ERRO".to_string(),
                    protocolo: String::new(),
                    motivo: e.to_string(),
                });
            }
        }
    }
    
    // Exportar para CSV
    let mut file = File::create("resultados.csv")?;
    
    // Cabeçalho
    writeln!(file, "Chave,Status,Protocolo,Motivo")?;
    
    // Dados
    for r in &resultados {
        writeln!(
            file,
            "{},{},{},\"{}\"",
            r.chave, r.status, r.protocolo, r.motivo
        )?;
    }
    
    println!("✅ Resultados exportados para resultados.csv");
    println!("Total: {} registros", resultados.len());
    
    Ok(())
}
```

## Exemplo 8: Dashboard de Certificados

```rust
use opensefaz_rs::Certificado;
use chrono::{Utc, Duration};

fn verificar_certificado(caminho: &str, senha: &str) -> Result<(), String> {
    let cert = Certificado::from_pem_file(caminho, senha)
        .map_err(|e| e.to_string())?;
    
    println!("\n=== Certificado ===");
    println!("Proprietário: {}", cert.proprietario);
    println!("Número de série: {}", cert.numero_serie);
    
    if !cert.esta_valido() {
        return Err("Certificado expirado!".to_string());
    }
    
    println!("✅ Válido");
    
    let dias_restantes = (cert.validade_fim - Utc::now()).num_days();
    println!("Dias restantes: {}", dias_restantes);
    
    if cert.esta_proximo_vencimento(30) {
        println!("⚠️ ATENÇÃO: Vence em menos de 30 dias!");
    }
    
    Ok(())
}

fn main() {
    let certificados = vec![
        ("empresa_a.pem", "senha1"),
        ("empresa_b.pem", "senha2"),
        ("empresa_c.pem", "senha3"),
    ];
    
    println!("=== Dashboard de Certificados ===");
    
    for (caminho, senha) in certificados {
        match verificar_certificado(caminho, senha) {
            Ok(_) => {}
            Err(e) => {
                println!("❌ Erro em {}: {}", caminho, e);
            }
        }
    }
}
```

---

**Mais exemplos:**

- [examples/ no repositório](https://github.com/opensefaz/opensefaz/tree/main/examples)
- [Documentação da API](api.md)

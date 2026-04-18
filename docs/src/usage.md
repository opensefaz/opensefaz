# Guia de Uso

Este guia cobre as principais funcionalidades do OpenSefaz com exemplos práticos.

## 1. Configuração Básica

### Criando Configuração

```rust
use opensefaz_rs::{Config, Ambiente};

// Configuração mínima
let config = Config::new(
    "99999999999999".to_string(),  // CNPJ (14 dígitos)
    "SP".to_string(),               // UF (2 letras)
    Ambiente::Homologacao,          // ou Ambiente::Producao
);
```

### Configuração Avançada

```rust
let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
)
.with_timeout(60)        // Timeout de 60 segundos
.with_retry(true, 5);    // Retry: habilitado, máx 5 tentativas
```

### Validando Configuração

```rust
match config.validar() {
    Ok(_) => println!("Configuração válida!"),
    Err(e) => eprintln!("Erro: {}", e),
}
```

## 2. Certificado Digital

### Carregando de Arquivo PEM

```rust
use opensefaz_rs::Certificado;

let certificado = Certificado::from_pem_file(
    "/caminho/certificado.pem",
    "senha_do_certificado"
)?;
```

### Carregando de String

```rust
let pem_str = std::fs::read_to_string("cert.pem")?;
let certificado = Certificado::from_pem_str(&pem_str, "senha")?;
```

### Verificando Validade

```rust
// Verificar se está válido
if certificado.esta_valido() {
    println!("Certificado válido!");
} else {
    println!("Certificado expirado ou inválido!");
}

// Verificar vencimento próximo (30 dias)
if certificado.esta_proximo_vencimento(30) {
    println!("⚠️ Certificado vence em menos de 30 dias!");
}

// Informações do certificado
println!("Proprietário: {}", certificado.proprietario);
println!("Número de série: {}", certificado.numero_serie);
println!("Válido até: {:?}", certificado.validade_fim);
```

### Boas Práticas com Senhas

```rust
// ❌ NÃO faça isso:
let certificado = Certificado::from_pem_file("cert.pem", "senha123");

// ✅ Faça isso:
let senha = std::env::var("CERT_SENHA")
    .expect("CERT_SENHA deve estar definida");
let certificado = Certificado::from_pem_file("cert.pem", &senha)?;
```

## 3. Criando Cliente NF-e

### Cliente Básico

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
);

let certificado = Certificado::from_pem_file("cert.pem", "senha")?;

let client = NfeClient::new(config, certificado)?;

println!("✅ Cliente criado com sucesso!");
```

### Cliente com Tratamento de Erro

```rust
match NfeClient::new(config, certificado) {
    Ok(client) => {
        println!("Cliente criado!");
        // Usar client...
    }
    Err(e) => {
        eprintln!("Erro ao criar cliente: {}", e);
        // Tratar erro...
    }
}
```

## 4. Consultando NF-e

### Consulta por Chave de Acesso

```rust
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
    let resultado = client.consultar_por_chave(chave).await?;
    
    println!("Status: {:?}", resultado.status);
    println!("Protocolo: {:?}", resultado.protocolo);
    println!("Motivo: {}", resultado.motivo);
    
    if let Some(data) = resultado.data_autorizacao {
        println!("Autorizada em: {}", data);
    }
    
    Ok(())
}
```

### Tratando Diferentes Status

```rust
use opensefaz_rs::types::Status;

match resultado.status {
    Status::Autorizado => {
        println!("✅ NF-e autorizada");
        println!("Protocolo: {}", resultado.protocolo.unwrap());
    }
    Status::Cancelado => {
        println!("❌ NF-e cancelada");
    }
    Status::Denegado => {
        println!("🚫 NF-e denegada");
    }
    Status::Rejeitado => {
        println!("⚠️ NF-e rejeitada: {}", resultado.motivo);
    }
    Status::EmProcessamento => {
        println!("⏳ NF-e em processamento");
    }
    Status::Desconhecido => {
        println("❓ Status desconhecido");
    }
}
```

### Validação de Chave Antes da Consulta

```rust
use opensefaz_rs::types::ChaveAcesso;

let chave = "42150899999999999999550010000000011234567890";

if !ChaveAcesso::validar(chave) {
    eprintln!("Chave de acesso inválida!");
    return;
}

if !ChaveAcesso::validar(chave) {
    eprintln!("Chave deve ter 44 dígitos!");
    return;
}

println!("Chave formatada: {}", ChaveAcesso::formatar(chave));
```

## 5. Status do Serviço

### Verificar se SEFAZ está Online

```rust
match client.consultar_status_servico().await {
    Ok(online) => {
        if online {
            println!("✅ SEFAZ online");
        } else {
            println!("❌ SEFAZ offline");
        }
    }
    Err(e) => {
        eprintln!("Erro ao consultar status: {}", e);
    }
}
```

### Retry Automático

```rust
let mut tentativas = 0;
let max_tentativas = 3;

while tentativas < max_tentativas {
    match client.consultar_status_servico().await {
        Ok(online) if online => {
            println!("✅ SEFAZ online");
            break;
        }
        Ok(_) => {
            tentativas += 1;
            println!("⏳ Tentativa {} de {}", tentativas, max_tentativas);
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }
        Err(e) => {
            eprintln!("Erro: {}", e);
            break;
        }
    }
}
```

## 6. Validações

### Validar CNPJ

```rust
use opensefaz_rs::utils;

let cnpj = "12345678000195";

if utils::validar_cnpj(cnpj) {
    println!("✅ CNPJ válido: {}", utils::formatar_cnpj(cnpj));
} else {
    println!("❌ CNPJ inválido");
}
```

### Validar CPF

```rust
let cpf = "12345678909";

if utils::validar_cpf(cpf) {
    println!("✅ CPF válido: {}", utils::formatar_cpf(cpf));
} else {
    println!("❌ CPF inválido");
}
```

### Validar Chave de Acesso

```rust
use opensefaz_rs::types::ChaveAcesso;

let chave = "42150899999999999999550010000000011234567890";

if ChaveAcesso::validar(chave) {
    println!("✅ Chave válida");
    println!("Formatada: {}", ChaveAcesso::formatar(chave));
} else {
    println!("❌ Chave inválida (deve ter 44 dígitos)");
}
```

### Calcular Dígito Verificador

```rust
use opensefaz_rs::utils;

let chave_sem_dv = "4215089999999999999955001000000001123456789";
let dv = utils::calcular_digito_verificador(chave_sem_dv);

println!("DV calculado: {}", dv);
println!("Chave completa: {}{}", chave_sem_dv, dv);
```

## 7. Formatação de Documentos

### Formatar CNPJ

```rust
use opensefaz_rs::utils;

let cnpj = "12345678000195";
println!("{}", utils::formatar_cnpj(cnpj));
// Saída: 12.345.678/0001-95
```

### Formatar CPF

```rust
let cpf = "12345678909";
println!("{}", utils::formatar_cpf(cpf));
// Saída: 123.456.789-09
```

### Formatar CEP

```rust
let cep = "01310100";
println!("{}", utils::formatar_cep(cep));
// Saída: 01310-100
```

## 8. Validação e Assinatura de XML

### Validar XML

```rust
let xml = std::fs::read_to_string("nfe.xml")?;

match client.validar_xml(&xml) {
    Ok(_) => println!("✅ XML válido"),
    Err(e) => eprintln!("❌ XML inválido: {}", e),
}
```

### Assinar XML (Futuro)

```rust
// Em implementação...
let xml_assinado = client.assinar_xml(&xml)?;
std::fs::write("nfe-assinada.xml", xml_assinado)?;
```

## 9. Compartilhamento entre Threads

### Usando Arc

```rust
use std::sync::Arc;
use tokio::task;

let client = Arc::new(NfeClient::new(config, certificado)?);

// Clonar para usar em múltiplas tasks
let client1 = Arc::clone(&client);
let client2 = Arc::clone(&client);

// Executar em paralelo
let task1 = task::spawn(async move {
    client1.consultar_por_chave("chave1").await
});

let task2 = task::spawn(async move {
    client2.consultar_por_chave("chave2").await
});

let (resultado1, resultado2) = tokio::join!(task1, task2);
```

## 10. Consultas em Lote

### Consultas Paralelas

```rust
use futures::future::join_all;

let chaves = vec![
    "42150899999999999999550010000000011234567890",
    "42150899999999999999550010000000011234567891",
    "42150899999999999999550010000000011234567892",
];

let futures = chaves.iter().map(|chave| {
    client.consultar_por_chave(chave)
});

let resultados = join_all(futures).await;

for (chave, resultado) in chaves.iter().zip(resultados) {
    match resultado {
        Ok(r) => println!("{}: {:?}", chave, r.status),
        Err(e) => println!("{}: Erro - {}", chave, e),
    }
}
```

## 11. Logging

### Configurando Logs

```rust
// No início do main
env_logger::init();

// Ou com configuração customizada
env_logger::Builder::from_env(
    env_logger::Env::default().default_filter_or("info")
).init();
```

### Níveis de Log

```bash
# Set via environment
RUST_LOG=debug cargo run
RUST_LOG=opensefaz_rs=trace cargo run
RUST_LOG=info cargo run
```

### Logs no Código

```rust
log::info!("Consultando NF-e: {}", chave);
log::debug!("Configuração: {:?}", config);
log::warn!("Certificado próximo do vencimento");
log::error!("Erro na consulta: {}", e);
```

## 12. Tratamento Avançado de Erros

### Match em Erros

```rust
use opensefaz_rs::Error;

match client.consultar_por_chave(chave).await {
    Ok(resultado) => {
        println!("Sucesso!");
    }
    Err(Error::ChaveAcessoInvalida(chave)) => {
        eprintln!("Chave inválida: {}", chave);
    }
    Err(Error::Rejeicao { codigo, mensagem }) => {
        eprintln!("Rejeição {}: {}", codigo, mensagem);
    }
    Err(Error::Certificado(msg)) => {
        eprintln!("Erro no certificado: {}", msg);
    }
    Err(Error::Comunicacao(e)) => {
        eprintln!("Erro de rede: {}", e);
    }
    Err(e) => {
        eprintln!("Erro desconhecido: {}", e);
    }
}
```

### Convertendo para Box Error

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(...);
    let certificado = Certificado::from_pem_file(...)?;
    let client = NfeClient::new(config, certificado)?;
    
    let resultado = client.consultar_por_chave(chave).await?;
    
    Ok(())
}
```

---

**Próximos passos:**

- **[Exemplos](examples.md)** - Casos de uso completos
- **[API Reference](api.md)** - Documentação detalhada da API
- **[CLI](cli.md)** - Uso da interface de linha de comando

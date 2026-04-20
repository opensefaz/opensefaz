# Guia de Uso

Este guia cobre as principais funcionalidades do OpenSefaz com exemplos práticos.

## 1. nfe-core - Configuração Básica

### Criando Configuração

```rust
use nfe_core::{Config, Ambiente};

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

## 2. nfe-core - Validações

### Validar CNPJ

```rust
use nfe_core::utils;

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
use nfe_core::types::ChaveAcesso;

let chave = "42150899999999550010000000011234567890";

if ChaveAcesso::validar(chave) {
    println!("✅ Chave válida");
    println!("Formatada: {}", ChaveAcesso::formatar(chave));
} else {
    println!("❌ Chave inválida (deve ter 44 dígitos)");
}
```

### Calcular Dígito Verificador

```rust
use nfe_core::utils;

let chave_sem_dv = "4215089999999955001000000001123456789";
let dv = utils::calcular_digito_verificador(chave_sem_dv);

println!("DV calculado: {}", dv);
println!("Chave completa: {}{}", chave_sem_dv, dv);
```

## 3. nfe-core - Formatação

### Formatar CNPJ

```rust
use nfe_core::utils;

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

## 4. nfe-transport - Certificado Digital

### Carregando Certificado

```rust
use nfe_transport::TransportCertificate;

let certificado = TransportCertificate::from_pem_file(
    "/caminho/certificado.pem",
    "senha_do_certificado"
)?;
```

### Carregando de String

```rust
let pem_str = std::fs::read_to_string("cert.pem")?;
let certificado = TransportCertificate::from_pem(&pem_str, private_key_pem, "senha")?;
```

### Verificando Validade

```rust
// Verificar se está válido
if certificado.is_valid() {
    println!("Certificado válido!");
} else {
    println!("Certificado expirado ou inválido!");
}

// Verificar vencimento próximo (30 dias)
if certificado.is_expiring_soon(30) {
    println!("⚠️ Certificado vence em menos de 30 dias!");
}

// Informações do certificado
println!("Número de série: {}", certificado.serial_number());
println!("Subject: {}", certificado.subject());
println!("Validade: {} até {}", certificado.validity_start(), certificado.validity_end());
```

## 5. nfe-transport - Cliente NF-e

### Cliente Básico

```rust
use nfe_core::{Config, Ambiente};
use nfe_transport::{NfeClient, TransportCertificate};

let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
);

let certificado = TransportCertificate::from_pem_file("cert.pem", "senha")?;
let client = NfeClient::new(config, certificado)?;

println!("✅ Cliente criado com sucesso!");
```

### Cliente com Tratamento de Erro

```rust
match NfeClient::new(config, certificado) {
    Ok(client) => {
        println!("Cliente criado!");
    }
    Err(e) => {
        eprintln!("Erro ao criar cliente: {}", e);
    }
}
```

## 6. nfe-transport - Consultando NF-e

### Consulta por Chave de Acesso

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );

    let certificado = TransportCertificate::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;

    let chave = "42150899999999550010000000011234567890";
    let resultado = client.consultar_por_chave(chave).await?;

    println!("Status: {:?}", resultado.status);
    println!("Protocolo: {:?}", resultado.protocolo);
    println!("Motivo: {}", resultado.motivo);

    Ok(())
}
```

### Tratando Diferentes Status

```rust
use nfe_core::types::Status;

match resultado.status {
    Status::Autorizado => {
        println!("✅ NF-e autorizada");
        if let Some(protocolo) = resultado.protocolo {
            println!("Protocolo: {}", protocolo);
        }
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
        println!("❓ Status desconhecido");
    }
}
```

## 7. nfe-transport - Status do Serviço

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

## 8. nfe-xml - Validação de XML

### Validar XML

```rust
use nfe_xml::validate::XmlValidator;

let xml = std::fs::read_to_string("nfe.xml")?;
let validator = XmlValidator::new();

match validator.validate_nfe(&xml) {
    Ok(_) => println!("✅ XML válido"),
    Err(e) => eprintln!("❌ XML inválido: {}", e),
}
```

### Extrair Chave de Acesso do XML

```rust
use nfe_xml::validate::XmlValidator;

let validator = XmlValidator::new();
let chave = validator.extract_chave_acesso(&xml)?;
println!("Chave: {}", nfe_core::types::ChaveAcesso::formatar(&chave));
```

### Verificar Status da NF-e

```rust
let validator = XmlValidator::new();

if validator.is_processed_nfe(&xml) {
    println!("NF-e já foi autorizada");
}

if validator.is_cancelled(&xml) {
    println!("NF-e foi cancelada");
}

if validator.is_denied(&xml) {
    println!("NF-e foi denegada");
}
```

## 9. nfe-xml - Parse de XML

### Parse Básico

```rust
use nfe_xml::parse;

let nfe: parse::NFe = parse::parse_nfe_xml(&xml)?;
println!("Emitente: {}", nfe.inf_nfe.emit.x_nome);
```

## 10. nfe-cli - Uso da CLI

```bash
# Ver ajuda
nfe --help

# Consultar NF-e
nfe --certificado ./cert.pem --senha 123456 --cnpj 99999999999999 \
  consultar 42150899999999550010000000011234567890

# Status do serviço
nfe --certificado ./cert.pem --senha 123456 --cnpj 99999999999999 status

# Validar XML
nfe validar nfe.xml

# Gerar chave de acesso
nfe gerar-chave --estado 42 --cnpj 99999999999999

# Formatar documentos
nfe formatar 12345678000195 --tipo cnpj
```

## 11. Logging

### Configurando Logs

```rust
env_logger::Builder::from_env(
    env_logger::Env::default().default_filter_or("info")
).init();
```

### Níveis de Log

```bash
RUST_LOG=debug cargo run
RUST_LOG=info cargo run
```

## 12. Tratamento de Erros

### Match em Erros

```rust
use nfe_core::error::Error;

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
    Err(e) => {
        eprintln!("Erro: {}", e);
    }
}
```

---

**Próximos passos:**

- **[Exemplos](examples.md)** - Casos de uso completos
- **[API Reference](api.md)** - Documentação detalhada da API
- **[CLI](cli.md)** - Uso da interface de linha de comando
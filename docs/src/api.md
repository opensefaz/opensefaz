# API Reference

Documentação completa da API do OpenSefaz.

## Crates Overview

| Crate | Descrição |
|-------|-----------|
| `nfe-core` | Tipos core, erros, configurações, validações |
| `nfe-xml` | Parse, validação e assinatura de XML |
| `nfe-transport` | Camada de transporte, cliente HTTP, SOAP |

---

## nfe-core

### `error` - Sistema de Erros

```rust
use nfe_core::error::{Error, Result};

pub enum Error {
    Config(String),
    Certificado(String),
    Comunicacao(String),
    Xml(String),
    Validacao(String),
    Assinatura(String),
    Rejeicao { codigo: u32, mensagem: String },
    ChaveAcessoInvalida(String),
    InvalidCnpj,
    DocumentoNaoEncontrado(String),
    Io(std::io::Error),
    Interno(String),
}

pub type Result<T> = std::result::Result<T, Error>;
```

**Exemplo:**
```rust
use nfe_core::error::{Error, Result};

fn exemplo() -> Result<()> {
    let config = Config::new(...)?;
    config.validar()?;
    Ok(())
}
```

---

### `config` - Configuração

#### `Ambiente`

```rust
use nfe_core::config::Ambiente;

pub enum Ambiente {
    Homologacao,
    Producao,
}

impl Ambiente {
    pub fn codigo(&self) -> u8;  // Homologacao=2, Producao=1
}
```

**Exemplo:**
```rust
let ambiente = Ambiente::Homologacao;
println!("Código: {}", ambiente.codigo());  // 2
```

#### `Config`

```rust
use nfe_core::config::{Config, Ambiente};

pub struct Config {
    pub cnpj: String,
    pub uf: String,
    pub ambiente: Ambiente,
    pub timeout_secs: u64,
    pub tentar_novamente: bool,
    pub max_tentativas: u32,
}

impl Config {
    pub fn new(cnpj: String, uf: String, ambiente: Ambiente) -> Self;
    pub fn validar(&self) -> Result<()>;
    pub fn with_timeout(self, timeout_secs: u64) -> Self;
    pub fn with_retry(self, tentar: bool, max_tentativas: u32) -> Self;
}
```

**Exemplo:**
```rust
let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
)
.with_timeout(60)
.with_retry(true, 5);
```

---

### `types` - Tipos de Dados

#### `Status`

```rust
use nfe_core::types::Status;

pub enum Status {
    Autorizado,
    Cancelado,
    Denegado,
    NaoVinculado,
    Rejeitado,
    EmProcessamento,
    Desconhecido,
}
```

#### `ConsultaResultado`

```rust
use nfe_core::types::ConsultaResultado;

pub struct ConsultaResultado {
    pub ch_access: String,
    pub status: Status,
    pub protocolo: Option<String>,
    pub data_autorizacao: Option<DateTime<Utc>>,
    pub motivo: String,
}
```

#### `ChaveAcesso`

```rust
use nfe_core::types::ChaveAcesso;

pub struct ChaveAcesso;

impl ChaveAcesso {
    pub fn validar(chave: &str) -> bool;
    pub fn formatar(chave: &str) -> String;
}
```

**Exemplo:**
```rust
use nfe_core::types::ChaveAcesso;

let chave = "42150899999999550010000000011234567890";
if ChaveAcesso::validar(chave) {
    println!("{}", ChaveAcesso::formatar(chave));
}
```

#### Outros Tipos

```rust
pub enum Versao { V7_00 }
pub enum TipoOperacao { Entrada, Saida }
pub enum Modelo { NFe, NFCe }

pub struct Emitente { /* ... */ }
pub struct Endereco { /* ... */ }
pub struct Produto { /* ... */ }
pub struct Totais { /* ... */ }
```

---

### `utils` - Funções Utilitárias

#### Formatação

```rust
use nfe_core::utils;

pub fn formatar_cnpj(cnpj: &str) -> String;   // "12.345.678/0001-95"
pub fn formatar_cpf(cpf: &str) -> String;     // "123.456.789-09"
pub fn formatar_cep(cep: &str) -> String;      // "01310-100"
```

#### Validação

```rust
pub fn validar_cnpj(cnpj: &str) -> bool;
pub fn validar_cpf(cpf: &str) -> bool;
```

#### Utilitários

```rust
pub fn calcular_digito_verificador(chave: &str) -> u8;
pub fn gerar_chave_acesso(cnpj: &str, estado: u8, serie: u16, numero_nfe: u32, tipo_emi: u8, codigo_numerico: u32) -> Result<String>;
pub fn formatar_chave_acesso(chave: &str) -> String;
pub fn validar_chave_acesso(chave: &str) -> bool;
```

**Exemplo:**
```rust
use nfe_core::utils;

let cnpj = "12345678000195";
if utils::validar_cnpj(cnpj) {
    println!("{}", utils::formatar_cnpj(cnpj));
}

let dv = utils::calcular_digito_verificador("4215089999999955001000000001123456789");
```

---

## nfe-xml

### `validate` - Validação de XML

```rust
use nfe_xml::validate::XmlValidator;

pub struct XmlValidator;

impl XmlValidator {
    pub fn new() -> Self;
    pub fn validate_nfe(&self, xml: &str) -> Result<()>;
    pub fn extract_chave_acesso(&self, xml: &str) -> Result<String>;
    pub fn extract_cnpj(&self, xml: &str, tag: &str) -> Option<String>;
    pub fn is_processed_nfe(&self, xml: &str) -> bool;
    pub fn is_cancelled(&self, xml: &str) -> bool;
    pub fn is_denied(&self, xml: &str) -> bool;
}
```

**Exemplo:**
```rust
use nfe_xml::validate::XmlValidator;

let validator = XmlValidator::new();
validator.validate_nfe(&xml)?;

let chave = validator.extract_chave_acesso(&xml)?;
if validator.is_cancelled(&xml) {
    println!("NF-e cancelada");
}
```

---

### `parse` - Parse de XML

```rust
use nfe_xml::parse;

pub fn parse_nfe_xml(xml: &str) -> Result<NFe>;
pub fn parse_nfe_proc(xml: &str) -> Result<NfeProc>;

// Structs
pub struct NFe { pub inf_nfe: InfNFe }
pub struct InfNFe { pub ide: Ide, pub emit: Emit, /* ... */ }
pub struct Ide { pub c_uf: u16, pub c_nf: String, /* ... */ }
pub struct Emit { pub cnpj: Option<String>, pub x_nome: String, /* ... */ }
```

**Exemplo:**
```rust
use nfe_xml::parse;

let nfe = parse::parse_nfe_xml(&xml)?;
println!("Emitente: {}", nfe.inf_nfe.emit.x_nome);
```

---

### `sign` - Assinatura de XML

```rust
use nfe_xml::sign::{XmlSigner, SignatureInfo};

pub struct XmlSigner {
    pub certificate_pem: String,
    pub private_key_pem: String,
}

impl XmlSigner {
    pub fn new(certificate_pem: &str, private_key_pem: &str) -> Self;
    pub fn sign_xml(&self, xml: &str, reference_id: Option<&str>) -> Result<String>;
    pub fn extract_signature(xml: &str) -> Option<String>;
    pub fn verify_signature(xml: &str, signature: &str) -> Result<bool>;
}

pub struct SignatureInfo { /* ... */ }
impl SignatureInfo {
    pub fn new(xml_id: &str, signature_value: &str, digest_value: &str, certificate: &str) -> Self;
    pub fn to_xml(&self) -> String;
}
```

---

## nfe-transport

### `client` - Cliente NF-e

```rust
use nfe_transport::{NfeClient, TransportCertificate};
use nfe_core::Config;

pub struct NfeClient;

impl NfeClient {
    pub fn new(config: Config, certificate: TransportCertificate) -> Result<Self>;

    // feature: async-tokio
    pub async fn consultar_por_chave(&self, chave_acesso: &str) -> Result<ConsultaResultado>;
    pub async fn consultar_status_servico(&self) -> Result<bool>;

    // feature: blocking
    pub fn enviar_xml(&self, xml: &str) -> Result<String>;
    pub fn cancelar_evento(&self, chave_acesso: &str, protocolo: &str, justificativa: &str) -> Result<String>;
    pub fn consultar_protocolo(&self, chave_acesso: &str) -> Result<Option<String>>;

    pub fn certificate(&self) -> &TransportCertificate;
}
```

**Exemplo:**
```rust
use nfe_transport::{NfeClient, TransportCertificate};

let cert = TransportCertificate::from_pem_file("cert.pem", "senha")?;
let client = NfeClient::new(config, cert)?;

let resultado = client.consultar_por_chave(chave).await?;
let protocolo = client.consultar_protocolo(chave)?;
```

---

### `soap` - Envelope SOAP

```rust
use nfe_transport::soap::SoapEnvelope;

pub struct SoapEnvelope;

impl SoapEnvelope {
    pub fn new() -> Self;
    pub fn with_action(self, action: &str) -> Self;
    pub fn build(&self, body: &str) -> String;

    pub fn build_nfe_consulta(chave_acesso: &str, tp_amb: &str) -> String;
    pub fn build_nfe_autorizacao(xml: &str, tp_amb: &str) -> String;
    pub fn build_nfe_cancelamento(chave_acesso: &str, n_prot: &str, x_just: &str, tp_amb: &str) -> String;

    pub fn parse_response(&self, response: &str) -> Result<String>;
    pub fn extract_protocol(&self, response: &str) -> Result<Option<String>>;
    pub fn extract_status_code(&self, response: &str) -> Result<u16>;
}
```

**Exemplo:**
```rust
use nfe_transport::soap::SoapEnvelope;

let xml = SoapEnvelope::build_nfe_consulta(chave, "2");
let motivo = envelope.parse_response(&response)?;
```

---

### `certificate` - Certificado de Transporte

```rust
use nfe_transport::certificate::TransportCertificate;

pub struct TransportCertificate;

impl TransportCertificate {
    pub fn from_pem(certificate: &str, private_key: &str, password: &str) -> Result<Self>;
    pub fn from_pem_file<P: AsRef<Path>>(path: P, password: &str) -> Result<Self>;

    pub fn is_valid(&self) -> bool;
    pub fn is_expiring_soon(&self, days: i64) -> bool;
    pub fn certificate_pem(&self) -> &str;
    pub fn private_key_pem(&self) -> &str;
    pub fn serial_number(&self) -> &str;
    pub fn subject(&self) -> &str;
    pub fn validity_start(&self) -> DateTime<Utc>;
    pub fn validity_end(&self) -> DateTime<Utc>;
}
```

**Exemplo:**
```rust
use nfe_transport::certificate::TransportCertificate;

let cert = TransportCertificate::from_pem_file("cert.pem", "senha")?;
if cert.is_valid() {
    println!("Validade até: {:?}", cert.validity_end());
}
```

---

## Features

### `blocking` (default)

Habilita a API síncrona do `NfeClient`. Usa `reqwest::blocking` internamente.

```toml
nfe-transport = "0.1"
```

Métodos disponíveis: `enviar_xml`, `cancelar_evento`, `consultar_protocolo`.

### `async-tokio`

Habilita a API assíncrona do `NfeClient`. Requer um executor Tokio.

```toml
nfe-transport = { version = "0.1", features = ["async-tokio"] }
tokio = { version = "1.0", features = ["full"] }
```

Métodos disponíveis: `consultar_por_chave`, `consultar_status_servico`.

### `sefaz-homologacao` (default)

Habilita o ambiente de testes da SEFAZ (`tpAmb=2`). Usado durante o desenvolvimento.

```toml
nfe-transport = "0.1"  # habilitado por padrão
```

### `sefaz-producao`

Habilita o ambiente de produção da SEFAZ (`tpAmb=1`). Documentos enviados têm validade fiscal real.

```toml
nfe-transport = { version = "0.1", default-features = false, features = ["blocking", "sefaz-producao"] }
```

### `openssl-vendored`

Compila OpenSSL estaticamente. Útil em ambientes sem OpenSSL instalado (ex.: Windows, Alpine Linux).

```toml
nfe-transport = { version = "0.1", features = ["openssl-vendored"] }
```

Para documentação detalhada com exemplos de combinações e casos de uso, veja **[Feature Flags](features.md)**.

---

## Versões

### Versão Atual: 0.1.0

### Changelog

**0.1.0** (Atual)
- ✅ nfe-core: Validações, tipos, configuração
- ✅ nfe-xml: Parse, validação de XML
- ✅ nfe-transport: Cliente, SOAP, certificados
- ✅ nfe-cli: Interface de linha de comando

**Em desenvolvimento**
- [ ] Integração SOAP real com SEFAZ
- [ ] Assinatura digital completa
- [ ] NFC-e
- [ ] CT-e

---

**Veja também:**

- **[Guia de Uso](usage.md)** - Tutoriais práticos
- **[Exemplos](examples.md)** - Casos de uso
- **[docs.rs](https://docs.rs/nfe-core)** - Documentação gerada
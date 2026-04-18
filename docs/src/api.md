# API Reference

Documentação completa da API do OpenSefaz.

## Modules

### `error`

Sistema de erros tipados.

```rust
pub enum Error {
    Config(String),
    Certificado(String),
    Comunicacao(reqwest::Error),
    Xml(String),
    Validacao(String),
    Assinatura(String),
    Rejeicao { codigo: u32, mensagem: String },
    ChaveAcessoInvalida(String),
    DocumentoNaoEncontrado(String),
    Io(std::io::Error),
    Interno(String),
}

pub type Result<T> = std::result::Result<T, Error>;
```

**Exemplo:**
```rust
use opensefaz_rs::{Error, Result};

fn exemplo() -> Result<()> {
    let config = Config::new(...);
    config.validar()?;  // Retorna Result<()>
    Ok(())
}
```

### `config`

Configuração do cliente.

#### `Ambiente`

```rust
pub enum Ambiente {
    Homologacao,
    Producao,
}

impl Ambiente {
    pub fn codigo(&self) -> u8;
}
```

**Exemplo:**
```rust
let ambiente = Ambiente::Homologacao;
println!("Código: {}", ambiente.codigo());  // 2
```

#### `Config`

```rust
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
    pub fn with_retry(self, tentar: bool, max: u32) -> Self;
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

### `certificate`

Gerenciamento de certificados digitais.

#### `Certificado`

```rust
pub struct Certificado {
    pub certificado_pem: String,
    pub chave_privada_pem: String,
    pub senha: String,
    pub validade_inicio: DateTime<Utc>,
    pub validade_fim: DateTime<Utc>,
    pub numero_serie: String,
    pub proprietario: String,
}

impl Certificado {
    pub fn from_pem_file<P: AsRef<Path>>(caminho: P, senha: &str) -> Result<Self>;
    pub fn from_pem_str(conteudo: &str, senha: &str) -> Result<Self>;
    pub fn esta_valido(&self) -> bool;
    pub fn esta_proximo_vencimento(&self, dias: u32) -> bool;
}
```

**Exemplo:**
```rust
let cert = Certificado::from_pem_file("cert.pem", "senha")?;

if cert.esta_valido() {
    println!("Válido até: {:?}", cert.validade_fim);
}

if cert.esta_proximo_vencimento(30) {
    println!("Vence em 30 dias!");
}
```

### `types`

Tipos e estruturas de dados.

#### `Status`

```rust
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
pub struct ChaveAcesso;

impl ChaveAcesso {
    pub fn validar(chave: &str) -> bool;
    pub fn formatar(chave: &str) -> String;
}
```

**Exemplo:**
```rust
let chave = "42150899999999999999550010000000011234567890";

if ChaveAcesso::validar(chave) {
    println!("{}", ChaveAcesso::formatar(chave));
}
```

#### Outros Tipos

```rust
pub enum Versao { V4_00 }
pub enum TipoOperacao { Entrada, Saida }
pub enum Modelo { NFe, NFCe }

pub struct Emitente { /* ... */ }
pub struct Endereco { /* ... */ }
pub struct Produto { /* ... */ }
pub struct Totais { /* ... */ }
```

### `nfe`

Cliente para operações com NF-e.

#### `NfeClient`

```rust
pub struct NfeClient {
    // campos privados
}

impl NfeClient {
    pub fn new(config: Config, certificado: Certificado) -> Result<Self>;
    
    pub async fn consultar_por_chave(&self, chave: &str) -> Result<ConsultaResultado>;
    pub async fn consultar_status_servico(&self) -> Result<bool>;
    pub fn assinar_xml(&self, xml: &str) -> Result<String>;
    pub fn validar_xml(&self, xml: &str) -> Result<()>;
}
```

**Exemplo:**
```rust
let client = NfeClient::new(config, certificado)?;

// Consultar
let resultado = client.consultar_por_chave(chave).await?;

// Status
let online = client.consultar_status_servico().await?;

// Validar XML
client.validar_xml(&xml)?;

// Assinar XML
let assinado = client.assinar_xml(&xml)?;
```

### `utils`

Funções utilitárias.

#### Formatação

```rust
pub fn formatar_cnpj(cnpj: &str) -> String;   // "12.345.678/0001-95"
pub fn formatar_cpf(cpf: &str) -> String;     // "123.456.789-09"
pub fn formatar_cep(cep: &str) -> String;     // "01310-100"
```

#### Validação

```rust
pub fn validar_cnpj(cnpj: &str) -> bool;
pub fn validar_cpf(cpf: &str) -> bool;
```

#### Utilitários

```rust
pub fn calcular_digito_verificador(chave: &str) -> u8;
pub fn gerar_numero_aleatorio() -> String;
```

**Exemplo:**
```rust
use opensefaz_rs::utils;

let cnpj = "12345678000195";
if utils::validar_cnpj(&cnpj) {
    println!("{}", utils::formatar_cnpj(&cnpj));
}

let dv = utils::calcular_digito_verificador("4215089999999999999955001000000001123456789");
```

## Traits

### `Display` para `Error`

Todos os erros implementam `Display`:

```rust
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
}
```

**Exemplo:**
```rust
match resultado {
    Ok(_) => {}
    Err(e) => eprintln!("Erro: {}", e),
}
```

### `Debug` para todos os tipos

Todos os tipos públicos implementam `Debug`:

```rust
println!("{:?}", config);
println!("{:#?}", resultado);  // Pretty print
```

## Exemplos Completos

### Exemplo 1: Consulta Simples

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let cert = Certificado::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, cert)?;
    
    let resultado = client
        .consultar_por_chave("42150899999999999999550010000000011234567890")
        .await?;
    
    println!("Status: {:?}", resultado.status);
    Ok(())
}
```

### Exemplo 2: Múltiplas Consultas

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};
use futures::future::join_all;

#[tokio::main]
async fn main() {
    let client = NfeClient::new(config, cert)?;
    
    let chaves = vec!["chave1", "chave2", "chave3"];
    
    let futures = chaves.iter().map(|chave| {
        client.consultar_por_chave(chave)
    });
    
    let resultados = join_all(futures).await;
    
    for resultado in resultados {
        match resultado {
            Ok(r) => println!("{:?}", r.status),
            Err(e) => eprintln!("Erro: {}", e),
        }
    }
}
```

### Exemplo 3: Validações

```rust
use opensefaz_rs::utils;

fn main() {
    let cnpj = "12345678000195";
    let cpf = "12345678909";
    let chave = "42150899999999999999550010000000011234567890";
    
    println!("CNPJ: {} - {}", 
        utils::formatar_cnpj(&cnpj),
        if utils::validar_cnpj(&cnpj) { "válido" } else { "inválido" }
    );
    
    println!("CPF: {} - {}",
        utils::formatar_cpf(&cpf),
        if utils::validar_cpf(&cpf) { "válido" } else { "inválido" }
    );
    
    println!("Chave: {}", opensefaz_rs::types::ChaveAcesso::formatar(chave));
}
```

## Erros Comuns

### `Error::Config`

```rust
// CNPJ inválido
let config = Config::new("123".to_string(), ...);
config.validar()?;  // Err: "CNPJ deve ter 14 dígitos"

// UF inválida
let config = Config::new(..., "S".to_string(), ...);
config.validar()?;  // Err: "UF deve ter 2 caracteres"
```

### `Error::Certificado`

```rust
// Arquivo não encontrado
Certificado::from_pem_file("nao_existe.pem", "senha")?;
// Err: "Arquivo de certificado não encontrado"

// Senha incorreta
Certificado::from_pem_file("cert.pem", "senha_errada")?;
// Err: "Senha incorreta" (futuro)
```

### `Error::ChaveAcessoInvalida`

```rust
client.consultar_por_chave("123").await?;
// Err: "Chave de acesso inválida: 123"
```

### `Error::Rejeicao`

```rust
// Quando a SEFAZ rejeitar
match resultado {
    Err(Error::Rejeicao { codigo, mensagem }) => {
        eprintln!("Rejeição {}: {}", codigo, mensagem);
    }
    _ => {}
}
```

## Features

### `sync` (default)

Habilita API síncrona:

```toml
[dependencies]
opensefaz-rs = "0.1"  # sync habilitado por default
```

### `async`

Habilita API assíncrona completa:

```toml
[dependencies]
opensefaz-rs = { version = "0.1", features = ["async"] }
tokio = { version = "1.0", features = ["full"] }
```

### `openssl-vendored`

Compila OpenSSL estaticamente:

```toml
[dependencies]
opensefaz-rs = { version = "0.1", features = ["openssl-vendored"] }
```

## Versões

### Versão Atual: 0.1.0

### Changelog

**0.1.0** (Atual)
- ✅ Validações de CNPJ/CPF/Chave
- ✅ Certificado digital A1
- ✅ Cliente NF-e básico
- ✅ CLI completa
- ✅ Sistema de erros

**Em desenvolvimento**
- [ ] Integração SOAP real
- [ ] Assinatura digital completa
- [ ] NFC-e
- [ ] CT-e

---

**Veja também:**

- **[Guia de Uso](usage.md)** - Tutoriais práticos
- **[Exemplos](examples.md)** - Casos de uso
- **[docs.rs](https://docs.rs/opensefaz-rs)** - Documentação gerada

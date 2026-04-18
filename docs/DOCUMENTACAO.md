# Documentação OpenSefaz

Bem-vindo à documentação completa do OpenSefaz!

## 📖 Índice

- [Visão Geral](#visão-geral)
- [Arquitetura](#arquitetura)
- [Instalação](#instalação)
- [Guia de Uso](#guia-de-uso)
- [API Reference](#api-reference)
- [Exemplos](#exemplos)
- [FAQ](#faq)

---

## Visão Geral

### O que é OpenSefaz?

**OpenSefaz** é um SDK completo escrito em Rust para integração com os sistemas da SEFAZ (Secretaria da Fazenda), permitindo a emissão, consulta e gerenciamento de documentos fiscais eletrônicos brasileiros.

### Para quem é?

- **Desenvolvedores Rust** que precisam integrar com NF-e, NFC-e, CT-e
- **Empresas** que buscam performance e segurança em sistemas fiscais
- **Contribuidores** que querem um projeto open-source robusto

### Por que Rust?

- **Segurança de memória**: Sem segfaults ou data races
- **Performance**: Comparável a C/C++
- **Confiabilidade**: Sistema de tipos previne erros em compile-time
- **Concorrência**: Async/await nativo

### Principais Features

✅ **Validações Fiscais**
- Validação de CNPJ com algoritmo do módulo 11
- Validação de CPF com dígitos verificadores
- Validação de chaves de acesso (44 dígitos)
- Cálculo automático de DV

✅ **Certificado Digital**
- Suporte a certificado A1 (formato PEM)
- Validação de validade e vencimento
- Carregamento seguro de chaves

✅ **NF-e (Nota Fiscal Eletrônica)**
- Consulta por chave de acesso
- Consulta por protocolo
- Status do serviço
- Estruturas completas do leiaute

✅ **CLI Completa**
- Comandos para todas operações principais
- Interface amigável e intuitiva
- Logs configuráveis

✅ **Utilitários**
- Formatação de CNPJ, CPF, CEP
- Geração de números aleatórios
- Helpers para XML

---

## Arquitetura

### Estrutura do Projeto

```
opensefaz/
├── opensefaz-rs/          # SDK principal (biblioteca)
│   ├── src/
│   │   ├── lib.rs         # Ponto de entrada e exports
│   │   ├── error.rs       # Tipos de erro (Result, Error)
│   │   ├── config.rs      # Configuração (Config, Ambiente)
│   │   ├── certificate.rs # Certificado digital (Certificado)
│   │   ├── nfe.rs         # Cliente NF-e (NfeClient)
│   │   ├── types.rs       # Tipos e structs de dados
│   │   └── utils.rs       # Funções utilitárias
│   └── Cargo.toml
│
├── opensefaz-cli/         # Interface de linha de comando
│   ├── src/
│   │   └── main.rs        # CLI com clap
│   └── Cargo.toml
│
├── examples/              # Exemplos de uso
│   ├── consulta_simples.rs
│   └── validacao_documentos.rs
│
└── docs/                  # Esta documentação
```

### Módulos Principais

#### 1. `error` - Sistema de Erros

```rust
pub enum Error {
    Config(String),           // Erro de configuração
    Certificado(String),      // Erro com certificado
    Comunicacao(reqwest::Error), // Erro de rede
    Xml(String),              // Erro ao processar XML
    Validacao(String),        // Erro de validação
    Assinatura(String),       // Erro na assinatura
    Rejeicao { codigo, mensagem }, // Rejeição SEFAZ
    ChaveAcessoInvalida(String),   // Chave inválida
    Io(std::io::Error),       // Erro de IO
}

pub type Result<T> = std::result::Result<T, Error>;
```

#### 2. `config` - Configuração

```rust
pub enum Ambiente {
    Homologacao,  // Ambiente de teste
    Producao,     // Ambiente real
}

pub struct Config {
    pub cnpj: String,
    pub uf: String,
    pub ambiente: Ambiente,
    pub timeout_secs: u64,
    pub tentar_novamente: bool,
    pub max_tentativas: u32,
}
```

#### 3. `certificate` - Certificado Digital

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
```

#### 4. `types` - Tipos de Dados

```rust
// Status de documentos
pub enum Status {
    Autorizado,
    Cancelado,
    Denegado,
    NaoVinculado,
    Rejeitado,
    EmProcessamento,
    Desconhecido,
}

// Resultado de consulta
pub struct ConsultaResultado {
    pub ch_access: String,
    pub status: Status,
    pub protocolo: Option<String>,
    pub data_autorizacao: Option<DateTime<Utc>>,
    pub motivo: String,
}

// Chave de acesso
pub struct ChaveAcesso {
    // 44 dígitos com validação
}
```

#### 5. `nfe` - Cliente NF-e

```rust
pub struct NfeClient {
    config: Config,
    certificado: Certificado,
    client: reqwest::Client,
}

impl NfeClient {
    pub fn new(config: Config, certificado: Certificado) -> Result<Self>;
    pub async fn consultar_por_chave(&self, chave: &str) -> Result<ConsultaResultado>;
    pub async fn consultar_status_servico(&self) -> Result<bool>;
    pub fn assinar_xml(&self, xml: &str) -> Result<String>;
    pub fn validar_xml(&self, xml: &str) -> Result<()>;
}
```

#### 6. `utils` - Utilitários

```rust
// Formatação
pub fn formatar_cnpj(cnpj: &str) -> String;
pub fn formatar_cpf(cpf: &str) -> String;
pub fn formatar_cep(cep: &str) -> String;

// Validação
pub fn validar_cnpj(cnpj: &str) -> bool;
pub fn validar_cpf(cpf: &str) -> bool;

// Chave de acesso
pub fn calcular_digito_verificador(chave: &str) -> u8;
pub fn gerar_numero_aleatorio() -> String;
```

---

## Instalação

### Pré-requisitos

- **Rust** 1.75 ou superior
- **OpenSSL** (para alguns recursos)

### Instalando Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustc --version  # Verificar instalação
```

### Instalando OpenSSL

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install pkg-config libssl-dev
```

**Fedora:**
```bash
sudo dnf install pkg-config openssl-devel
```

**Arch Linux:**
```bash
sudo pacman -S pkg-config openssl
```

**macOS:**
```bash
brew install openssl
```

### Adicionando ao Projeto

**Opção 1: Via Git (Recomendado)**
```toml
[dependencies]
opensefaz-rs = { git = "https://github.com/opensefaz/opensefaz.git" }
tokio = { version = "1.0", features = ["full"] }
```

**Opção 2: Local (Desenvolvimento)**
```toml
[dependencies]
opensefaz-rs = { path = "../opensefaz/opensefaz-rs" }
tokio = { version = "1.0", features = ["full"] }
```

**Opção 3: crates.io (Após publicação)**
```toml
[dependencies]
opensefaz-rs = "0.1"
tokio = { version = "1.0", features = ["full"] }
```

### Features

```toml
[dependencies.opensefaz-rs]
version = "0.1"
features = ["sync"]  # API síncrona (padrão)
# features = ["async"]  # API assíncrona
# features = ["openssl-vendored"]  # OpenSSL estático
```

---

## Guia de Uso

### 1. Configuração Básica

```rust
use opensefaz_rs::{Config, Ambiente};

// Configuração mínima
let config = Config::new(
    "99999999999999".to_string(),  // CNPJ (14 dígitos)
    "SP".to_string(),               // UF (2 letras)
    Ambiente::Homologacao,          // Ambiente
);

// Configuração avançada
let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
)
.with_timeout(60)                    // Timeout em segundos
.with_retry(true, 5);                // Retry: enabled, max 5 tentativas
```

### 2. Carregando Certificado

```rust
use opensefaz_rs::Certificado;

// De arquivo PEM
let certificado = Certificado::from_pem_file(
    "/caminho/certificado.pem",
    "senha_do_certificado"
)?;

// De string PEM
let pem_str = std::fs::read_to_string("cert.pem")?;
let certificado = Certificado::from_pem_str(&pem_str, "senha")?;

// Verificar validade
if !certificado.esta_valido() {
    println!("Certificado expirado!");
}

// Verificar vencimento próximo (30 dias)
if certificado.esta_proximo_vencimento(30) {
    println!("Certificado vence em breve!");
}

println!("Proprietário: {}", certificado.proprietario);
println!("Válido até: {:?}", certificado.validade_fim);
```

### 3. Criando Cliente NF-e

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
);

let certificado = Certificado::from_pem_file("cert.pem", "senha")?;

let client = NfeClient::new(config, certificado)?;

println!("Cliente criado com sucesso!");
```

### 4. Consultando NF-e

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;
    
    // Consultar por chave de acesso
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

### 5. Validando Documentos

```rust
use opensefaz_rs::utils;

// Validar CNPJ
let cnpj = "12345678000195";
if utils::validar_cnpj(cnpj) {
    println!("CNPJ válido: {}", utils::formatar_cnpj(cnpj));
} else {
    println!("CNPJ inválido!");
}

// Validar CPF
let cpf = "12345678909";
if utils::validar_cpf(cpf) {
    println!("CPF válido: {}", utils::formatar_cpf(cpf));
}

// Validar Chave de Acesso
let chave = "42150899999999999999550010000000011234567890";
if opensefaz_rs::types::ChaveAcesso::validar(chave) {
    println!("Chave válida!");
    println!("Formatada: {}", 
        opensefaz_rs::types::ChaveAcesso::formatar(chave)
    );
}

// Formatar CEP
let cep = "01310100";
println!("CEP: {}", utils::formatar_cep(cep));
```

### 6. Status do Serviço

```rust
#[tokio::main]
async fn main() {
    let client = NfeClient::new(config, certificado)?;
    
    match client.consultar_status_servico().await {
        Ok(online) => {
            if online {
                println!("✅ SEFAZ online");
            } else {
                println!("❌ SEFAZ offline");
            }
        }
        Err(e) => println!("Erro: {}", e),
    }
}
```

### 7. Validação e Assinatura de XML

```rust
// Validar XML
let xml = std::fs::read_to_string("nfe.xml")?;

match client.validar_xml(&xml) {
    Ok(_) => println!("XML válido!"),
    Err(e) => println!("XML inválido: {}", e),
}

// Assinar XML (implementação futura)
let xml_assinado = client.assinar_xml(&xml)?;
std::fs::write("nfe-assinada.xml", xml_assinado)?;
```

---

## API Reference

### Config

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

### Ambiente

```rust
pub enum Ambiente {
    Homologacao,  // Código: 2
    Producao,     // Código: 1
}

impl Ambiente {
    pub fn codigo(&self) -> u8;
}
```

### Certificado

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

### NfeClient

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

### Types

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

pub struct ConsultaResultado {
    pub ch_access: String,
    pub status: Status,
    pub protocolo: Option<String>,
    pub data_autorizacao: Option<DateTime<Utc>>,
    pub motivo: String,
}

pub struct ChaveAcesso;

impl ChaveAcesso {
    pub fn validar(chave: &str) -> bool;
    pub fn formatar(chave: &str) -> String;
}
```

### Utils

```rust
// Formatação
pub fn formatar_cnpj(cnpj: &str) -> String;   // 12.345.678/0001-95
pub fn formatar_cpf(cpf: &str) -> String;     // 123.456.789-09
pub fn formatar_cep(cep: &str) -> String;     // 01310-100

// Validação
pub fn validar_cnpj(cnpj: &str) -> bool;
pub fn validar_cpf(cpf: &str) -> bool;

// Utilitários
pub fn calcular_digito_verificador(chave: &str) -> u8;
pub fn gerar_numero_aleatorio() -> String;
```

### Error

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

---

## Exemplos

### Exemplo 1: Validação Rápida

```rust
use opensefaz_rs::utils;

fn main() {
    // Validar e formatar CNPJ
    let cnpj = "12345678000195";
    if utils::validar_cnpj(cnpj) {
        println!("✅ CNPJ: {}", utils::formatar_cnpj(cnpj));
    }
    
    // Validar e formatar CPF
    let cpf = "12345678909";
    if utils::validar_cpf(cpf) {
        println!("✅ CPF: {}", utils::formatar_cpf(cpf));
    }
    
    // Validar chave de acesso
    let chave = "42150899999999999999550010000000011234567890";
    if opensefaz_rs::types::ChaveAcesso::validar(chave) {
        println!("✅ Chave: {}", opensefaz_rs::types::ChaveAcesso::formatar(chave));
    }
}
```

### Exemplo 2: Consulta Completa

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configurar
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    // Carregar certificado
    let certificado = Certificado::from_pem_file("./cert.pem", "senha123")?;
    
    // Criar cliente
    let client = NfeClient::new(config, certificado)?;
    
    // Verificar status
    println!("Verificando status do serviço...");
    if client.consultar_status_servico().await? {
        println!("✅ SEFAZ online\n");
    }
    
    // Consultar NF-e
    let chave = "42150899999999999999550010000000011234567890";
    println!("Consultando NF-e: {}", chave);
    
    let resultado = client.consultar_por_chave(chave).await?;
    
    println!("\n=== Resultado ===");
    println!("Status: {:?}", resultado.status);
    println!("Protocolo: {:?}", resultado.protocolo);
    println!("Motivo: {}", resultado.motivo);
    
    if let Some(data) = resultado.data_autorizacao {
        println!("Data: {}", data.format("%d/%m/%Y %H:%M:%S"));
    }
    
    Ok(())
}
```

### Exemplo 3: Múltiplas Consultas

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};
use futures::future::join_all;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("./cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;
    
    let chaves = vec![
        "42150899999999999999550010000000011234567890",
        "42150899999999999999550010000000011234567891",
        "42150899999999999999550010000000011234567892",
    ];
    
    // Consultar em paralelo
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
    
    Ok(())
}
```

### Exemplo 4: Tratamento de Erros

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente, Error};

#[tokio::main]
async fn main() {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = match Certificado::from_pem_file("./cert.pem", "senha") {
        Ok(cert) => cert,
        Err(Error::Certificado(e)) => {
            eprintln!("Erro no certificado: {}", e);
            return;
        }
        Err(e) => {
            eprintln!("Erro: {}", e);
            return;
        }
    };
    
    let client = match NfeClient::new(config, certificado) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Erro ao criar cliente: {}", e);
            return;
        }
    };
    
    match client.consultar_por_chave("123").await {
        Ok(resultado) => println!("Status: {:?}", resultado.status),
        Err(Error::ChaveAcessoInvalida(chave)) => {
            eprintln!("Chave inválida: {}", chave);
        }
        Err(Error::Rejeicao { codigo, mensagem }) => {
            eprintln!("Rejeição {}: {}", codigo, mensagem);
        }
        Err(e) => eprintln!("Erro: {}", e),
    }
}
```

---

## CLI Reference

### Instalação

```bash
cargo install opensefaz-cli
# ou
cargo build --release -p opensefaz-cli
```

### Comandos

#### Consultar NF-e
```bash
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  consultar 42150899999999999999550010000000011234567890
```

#### Status do Serviço
```bash
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  status
```

#### Validar XML
```bash
opensefaz validar nfe.xml
```

#### Assinar XML
```bash
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  assinar nfe.xml --saida nfe-assinada.xml
```

#### Gerar Chave
```bash
opensefaz gerar-chave --estado 42 --cnpj 99999999999999
```

#### Formatar Documentos
```bash
# CNPJ
opensefaz formatar 12345678000195 --tipo cnpj

# CPF
opensefaz formatar 12345678909 --tipo cpf

# CEP
opensefaz formatar 01310100 --tipo cep

# Automático
opensefaz formatar 12345678000195
```

#### Verificar Certificado
```bash
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  certificado
```

---

## FAQ

### Perguntas Frequentes

#### 1. Preciso de certificado digital para usar?

**Sim**, para operações reais com a SEFAZ é necessário certificado digital A1 (arquivo) ou A3 (hardware). Para testes das validações (CNPJ, CPF, chave), não é necessário.

#### 2. Funciona em produção?

As validações (CNPJ, CPF, chave de acesso) funcionam perfeitamente. Para consultas reais à SEFAZ, você precisa implementar as chamadas SOAP específicas para seu estado.

#### 3. Quais estados são suportados?

A estrutura suporta todos os estados. As URLs dos webservices precisam ser configuradas conforme o estado de atuação.

#### 4. Como obtenho um certificado digital?

Certificados A1 podem ser obtidos em certificadoras credenciadas (Serasa, SPC, Certisign, etc.). O arquivo vem em formato `.pfx` ou `.pem`.

#### 5. É seguro armazenar a senha do certificado?

**Não armazene senhas em código!** Use variáveis de ambiente ou sistemas de secrets management:

```rust
let senha = std::env::var("CERT_SENHA")?;
let cert = Certificado::from_pem_file("cert.pem", &senha)?;
```

#### 6. Posso usar em sistemas concurrentes?

**Sim!** Rust garante thread-safety. Você pode compartilhar o `NfeClient` entre threads usando `Arc`:

```rust
use std::sync::Arc;

let client = Arc::new(NfeClient::new(config, cert)?);

// Clonar para usar em múltiplas threads
let client1 = Arc::clone(&client);
let client2 = Arc::clone(&client);
```

#### 7. Como faço para testar sem certificado real?

Use o ambiente de homologação e crie certificados de teste. Muitas SEFAZ estaduais fornecem certificados de teste.

#### 8. Qual a performance?

Rust é extremamente rápido. Validações de CNPJ/CPF são feitas em microssegundos. Consultas de rede dependem da SEFAZ.

#### 9. Posso contribuir?

**Sim!** Veja o [CONTRIBUTING.md](CONTRIBUTING.md) para detalhes.

#### 10. Tem suporte?

Abra issues no GitHub ou participe das discussions.

---

## Links Úteis

- [Portal da NF-e](http://www.nfe.fazenda.gov.br/)
- [Documentação Técnica](http://www.nfe.fazenda.gov.br/portal/documentacaoAcesso.asp?tipo=2)
- [Layout da NF-e](http://www.nfe.fazenda.gov.br/portal/documentacaoAcesso.asp?tipo=5)
- [GitHub do Projeto](https://github.com/opensefaz/opensefaz)
- [Rust Book](https://doc.rust-lang.org/book/)

---

**OpenSefaz** - Desenvolvido com 🦀 Rust

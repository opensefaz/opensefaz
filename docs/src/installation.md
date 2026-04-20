# Instalação

## Pré-requisitos

Antes de começar, você precisa ter instalado:

### 1. Rust

**Versão mínima:** Rust 1.75 ou superior

#### Instalando Rust

```bash
# Linux/macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Verificar instalação
rustc --version
cargo --version
```

#### Atualizando Rust

```bash
rustup update
```

### 2. OpenSSL (opcional)

Necessário apenas para alguns recursos de criptografia.

#### Ubuntu/Debian

```bash
sudo apt-get update
sudo apt-get install pkg-config libssl-dev
```

#### Fedora

```bash
sudo dnf install pkg-config openssl-devel
```

#### Arch Linux

```bash
sudo pacman -S pkg-config openssl
```

#### macOS

```bash
brew install openssl
```

#### Windows

Use a feature `openssl-vendored` para compilar OpenSSL estaticamente:

```toml
[dependencies]
nfe-transport = { version = "0.1", features = ["openssl-vendored"] }
```

## Instalando os Crates

### Opção 1: Via Git (Recomendado)

Adicione ao seu `Cargo.toml`:

```toml
[dependencies]
nfe-core = { git = "https://github.com/opensefaz/opensefaz.git" }
nfe-transport = { git = "https://github.com/opensefaz/opensefaz.git" }
tokio = { version = "1.0", features = ["full"] }
```

Para usar uma versão específica:

```toml
[dependencies]
nfe-core = { git = "https://github.com/opensefaz/opensefaz.git", tag = "v0.1.0" }
nfe-transport = { git = "https://github.com/opensefaz/opensefaz.git", tag = "v0.1.0" }
```

### Opção 2: Local (Desenvolvimento)

Se você está desenvolvendo o OpenSefaz:

```toml
[dependencies]
nfe-core = { path = "../opensefaz/nfe-core" }
nfe-transport = { path = "../opensefaz/nfe-transport" }
tokio = { version = "1.0", features = ["full"] }
```

### Opção 3: crates.io (Após publicação)

```toml
[dependencies]
nfe-core = "0.1"
nfe-transport = "0.1"
tokio = { version = "1.0", features = ["full"] }
```

## Usando Crates Individuais

### nfe-core (validações, tipos, configurações)

```toml
[dependencies]
nfe-core = "0.1"
```

Uso:
```rust
use nfe_core::{Config, Ambiente, utils};

fn main() {
    println!("{}", utils::validar_cnpj("12345678000195"));
}
```

### nfe-xml (parsing e validação de XML)

```toml
[dependencies]
nfe-core = "0.1"
nfe-xml = "0.1"
```

Uso:
```rust
use nfe_xml::{XmlValidator, parse};

let validator = XmlValidator::new();
validator.validate_nfe(xml)?;
```

### nfe-transport (comunicação SEFAZ)

```toml
[dependencies]
nfe-core = "0.1"
nfe-xml = "0.1"
nfe-transport = "0.1"
tokio = { version = "1.0", features = ["full"] }
```

## Features

O OpenSefaz suporta várias features opcionais:

| Feature | Crate | Descrição | Default |
|---------|-------|-----------|---------|
| `sync` | nfe-transport | API síncrona (padrão, reqwest/blocking) | ✅ |
| `async` | nfe-transport | API assíncrona completa | ❌ |
| `openssl-vendored` | nfe-transport | Compila OpenSSL estaticamente | ❌ |

### Exemplo de configuração

```toml
[dependencies]
nfe-transport = { version = "0.1", features = ["async"] }
tokio = { version = "1.0", features = ["full"] }
```

## Instalando a CLI

### Build Manual

```bash
# Clonar repositório
git clone https://github.com/opensefaz/opensefaz.git
cd opensefaz

# Build em release
cargo build --release -p nfe-cli

# O binário estará em:
# ./target/release/nfe
```

### Adicionar ao PATH

```bash
# Linux/macOS
cp ./target/release/nfe ~/.local/bin/

# Ou adicionar ao .bashrc/.zshrc
export PATH="$PATH:$(pwd)/target/release"
```

## Verificando a Instalação

### Testando nfe-core

```rust
use nfe_core::utils;

fn main() {
    let cnpj = "12345678000195";
    println!("CNPJ válido: {}", utils::validar_cnpj(cnpj));
    println!("CNPJ formatado: {}", utils::formatar_cnpj(cnpj));
}
```

Execute:
```bash
cargo run
```

Saída:
```
CNPJ válido: true
CNPJ formatado: 12.345.678/0001-95
```

### Testando a CLI

```bash
# Ver ajuda
./target/release/nfe --help

# Testar formatação
./target/release/nfe formatar 12345678000195

# Gerar chave de acesso
./target/release/nfe gerar-chave --estado 42
```

## Troubleshooting

### Erro: OpenSSL não encontrado

**Sintoma:**
```
error: failed to run custom build command for `openssl-sys`
```

**Solução:**

1. Instale OpenSSL (veja seção de pré-requisitos)
2. Ou use a feature `openssl-vendored`:

```toml
[dependencies]
nfe-transport = { version = "0.1", features = ["openssl-vendored"] }
```

### Erro: Versão do Rust desatualizada

**Sintoma:**
```
error[E0658]: use of unstable library feature
```

**Solução:**

```bash
rustup update
rustc --version  # Deve ser 1.75+
```

### Erro: Dependências conflitantes

**Sintoma:**
```
error: failed to select a version for `tokio`
```

**Solução:**

```bash
cargo update
cargo tree
```

## Atualização

### Atualizando os crates

```bash
# Atualizar para última versão do git
cargo update -p nfe-core
cargo update -p nfe-transport

# Atualizar versão específica
cargo update -p nfe-core --precise 0.1.0
```

## Próximos Passos

Agora que o OpenSefaz está instalado:

1. **[Guia de Uso](usage.md)** - Aprenda a usar as features principais
2. **[Exemplos](examples.md)** - Veja casos de uso reais
3. **[API Reference](api.md)** - Explore a documentação completa

---

**Dúvidas?** Abra uma issue no [GitHub](https://github.com/opensefaz/opensefaz/issues)
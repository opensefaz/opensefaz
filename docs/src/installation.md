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
opensefaz-rs = { version = "0.1", features = ["openssl-vendored"] }
```

## Instalando o OpenSefaz

### Opção 1: Via Git (Recomendado)

Adicione ao seu `Cargo.toml`:

```toml
[dependencies]
opensefaz-rs = { git = "https://github.com/opensefaz/opensefaz.git" }
tokio = { version = "1.0", features = ["full"] }
```

Para usar uma versão específica:

```toml
[dependencies]
opensefaz-rs = { git = "https://github.com/opensefaz/opensefaz.git", branch = "main" }
# ou por tag
opensefaz-rs = { git = "https://github.com/opensefaz/opensefaz.git", tag = "v0.1.0" }
```

### Opção 2: Local (Desenvolvimento)

Se você está desenvolvendo o OpenSefaz:

```toml
[dependencies]
opensefaz-rs = { path = "../opensefaz/opensefaz-rs" }
tokio = { version = "1.0", features = ["full"] }
```

### Opção 3: crates.io (Após publicação)

```toml
[dependencies]
opensefaz-rs = "0.1"
tokio = { version = "1.0", features = ["full"] }
```

## Features

O OpenSefaz suporta várias features opcionais:

```toml
[dependencies.opensefaz-rs]
version = "0.1"
features = [
    "sync",              # API síncrona (padrão, habilitada por default)
    "async",             # API assíncrona
    "openssl-vendored",  # Compila OpenSSL estaticamente
]
```

### Features disponíveis

| Feature | Descrição | Default |
|---------|-----------|---------|
| `sync` | Habilita API síncrona com reqwest/blocking | ✅ |
| `async` | Habilita API assíncrona completa | ❌ |
| `openssl-vendored` | Compila OpenSSL estaticamente | ❌ |

### Exemplo de configuração

```toml
[dependencies]
opensefaz-rs = { version = "0.1", features = ["async"] }
tokio = { version = "1.0", features = ["full"] }
```

## Instalando a CLI

### Via Cargo Install (após publicação)

```bash
cargo install opensefaz-cli
```

### Build manual

```bash
# Clonar repositório
git clone https://github.com/opensefaz/opensefaz.git
cd opensefaz

# Build em release
cargo build --release -p opensefaz-cli

# O binário estará em:
# ./target/release/opensefaz
```

### Adicionar ao PATH

```bash
# Linux/macOS
cp ./target/release/opensefaz ~/.local/bin/

# Ou adicionar ao .bashrc/.zshrc
export PATH="$PATH:$(pwd)/target/release"
```

## Verificando a Instalação

### Testando a biblioteca

Crie um projeto de teste:

```bash
cargo new teste-opensefaz
cd teste-opensefaz
```

Edite `Cargo.toml`:

```toml
[package]
name = "teste-opensefaz"
version = "0.1.0"
edition = "2021"

[dependencies]
opensefaz-rs = { git = "https://github.com/opensefaz/opensefaz.git" }
tokio = { version = "1.0", features = ["full"] }
```

Edite `src/main.rs`:

```rust
use opensefaz_rs::utils;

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

Saída esperada:

```
CNPJ válido: true
CNPJ formatado: 12.345.678/0001-95
```

### Testando a CLI

```bash
# Ver ajuda
opensefaz --help

# Testar formatação
opensefaz formatar 12345678000195

# Gerar chave de acesso
opensefaz gerar-chave --estado 42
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
opensefaz-rs = { version = "0.1", features = ["openssl-vendored"] }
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

Atualize seu `Cargo.lock`:

```bash
cargo update
```

Ou verifique versões compatíveis:

```bash
cargo tree
```

### Build lento

**Solução:**

Use build em release para otimização:

```bash
cargo build --release
```

Ou habilite cache:

```bash
# Instalar sccache
cargo install sccache

# Configurar
export RUSTC_WRAPPER=sccache

# Build
cargo build
```

## Atualização

### Atualizando a biblioteca

```bash
# Atualizar para última versão do git
cargo update -p opensefaz-rs

# Atualizar versão específica
cargo update -p opensefaz-rs --precise 0.1.0
```

### Atualizando a CLI

```bash
cargo install --force opensefaz-cli
```

## Desinstalação

### Remover biblioteca

Remova do `Cargo.toml`:

```toml
[dependencies]
# opensefaz-rs = "0.1"  # Comente ou remova
```

Limpe o build:

```bash
cargo clean
```

### Remover CLI

```bash
# Se instalado via cargo install
cargo uninstall opensefaz-cli

# Ou remova manualmente
rm ~/.local/bin/opensefaz
```

## Próximos Passos

Agora que o OpenSefaz está instalado:

1. **[Guia de Uso](usage.md)** - Aprenda a usar as features principais
2. **[Exemplos](examples.md)** - Veja casos de uso reais
3. **[API Reference](api.md)** - Explore a documentação completa

---

**Dúvidas?** Abra uma issue no [GitHub](https://github.com/opensefaz/opensefaz/issues)

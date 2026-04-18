# Comandos Úteis - OpenSefaz

## 🚀 Primeiros Passos

### Instalar Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Clonar o Projeto
```bash
git clone https://github.com/opensefaz/opensefaz.git
cd opensefaz
```

## 🛠️ Desenvolvimento

### Build
```bash
# Build debug
cargo build

# Build release
cargo build --release

# Build apenas da biblioteca
cargo build -p opensefaz-rs

# Build apenas da CLI
cargo build -p opensefaz-cli
```

### Testes
```bash
# Todos os testes
cargo test

# Testes da biblioteca
cargo test -p opensefaz-rs

# Testes da CLI
cargo test -p opensefaz-cli

# Testes com output
cargo test -- --nocapture

# Testes específicos
cargo test test_validar_cnpj

# Coverage (requer cargo-tarpaulin)
cargo tarpaulin --out Html
```

### Lint e Formatação
```bash
# Verificar formatação
cargo fmt --check

# Formatar código
cargo fmt

# Rodar clippy
cargo clippy

# Clippy com warnings como erro
cargo clippy -- -D warnings
```

### Exemplos
```bash
# Rodar exemplo de validação
cargo run --example validacao_documentos

# Rodar exemplo de consulta
cargo run --example consulta_simples
```

## 📦 Uso da CLI

### Ajuda
```bash
cargo run --bin opensefaz -- --help
cargo run --bin opensefaz -- consultar --help
```

### Consultar NF-e
```bash
cargo run --bin opensefaz -- \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  consultar 42150899999999999999550010000000011234567890
```

### Status do Serviço
```bash
cargo run --bin opensefaz -- \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  status
```

### Validar XML
```bash
cargo run --bin opensefaz -- validar nfe.xml
```

### Assinar XML
```bash
cargo run --bin opensefaz -- \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  assinar nfe.xml --saida nfe-assinada.xml
```

### Gerar Chave de Acesso
```bash
cargo run --bin opensefaz -- gerar-chave --estado 42
cargo run --bin opensefaz -- gerar-chave --estado SP --cnpj 99999999999999
```

### Formatar Documentos
```bash
# CNPJ
cargo run --bin opensefaz -- formatar 12345678000195 --tipo cnpj

# CPF
cargo run --bin opensefaz -- formatar 12345678909 --tipo cpf

# CEP
cargo run --bin opensefaz -- formatar 01310100 --tipo cep

# Automático (detecta pelo tamanho)
cargo run --bin opensefaz -- formatar 12345678000195
```

## 🔧 Uso como Biblioteca

### Adicionar ao Cargo.toml
```toml
[dependencies]
opensefaz-rs = { path = "../opensefaz-rs" }
tokio = { version = "1.0", features = ["full"] }
```

### Exemplo de Código
```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    let certificado = Certificado::from_pem_file("./cert.pem", "senha")?;
    let client = NfeClient::new(config, certificado)?;
    
    let resultado = client
        .consultar_por_chave("42150899999999999999550010000000011234567890")
        .await?;
    
    println!("Status: {:?}", resultado.status);
    Ok(())
}
```

## 🧪 Debug

### Logs
```bash
# Ver logs detalhados
RUST_LOG=debug cargo run --example consulta_simples

# Logs específicos por módulo
RUST_LOG=opensefaz_rs=trace cargo test
```

### Backtrace
```bash
# Habilitar backtrace em caso de erro
RUST_BACKTRACE=1 cargo run --bin opensefaz -- consultar 123

# Backtrace completo
RUST_BACKTRACE=full cargo test
```

## 📊 Análise de Código

### Verificar dependências
```bash
cargo tree
cargo tree -p opensefaz-rs
```

### Audit de segurança
```bash
cargo install cargo-audit
cargo audit
```

### Verificar outdated
```bash
cargo install cargo-outdated
cargo outdated
```

## 🚀 Publicação

### Check antes de publicar
```bash
cargo publish --dry-run
```

### Publicar crate
```bash
# Publicar biblioteca
cd opensefaz-rs
cargo publish

# Publicar CLI
cd ../opensefaz-cli
cargo publish
```

## 🔥 Performance

### Build otimizado
```bash
cargo build --release
```

### Benchmark (requer cargo-criterion)
```bash
cargo install cargo-criterion
cargo criterion
```

## 🧹 Limpeza

### Limpar build
```bash
# Limpar debug
cargo clean

# Limpar release
cargo clean -p opensefaz-rs --release

# Limpar tudo
cargo clean
```

## 📝 Git

### Hooks de pré-commit
```bash
# Adicionar hooks
cat > .git/hooks/pre-commit << 'EOF'
#!/bin/bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
EOF
chmod +x .git/hooks/pre-commit
```

## 🐛 Troubleshooting

### Erros de compilação
```bash
# Atualizar dependências
cargo update

# Limpar e rebuild
cargo clean && cargo build
```

### Problemas com OpenSSL
```bash
# Ubuntu/Debian
sudo apt-get install pkg-config libssl-dev

# Fedora
sudo dnf install pkg-config openssl-devel

# Arch
sudo pacman -S pkg-config openssl

# Ou usar feature vendored
cargo build --features openssl-vendored
```

## 📚 Recursos

- [Documentação Rust](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/)

---

**OpenSefaz** - Desenvolvido com 🦀 Rust

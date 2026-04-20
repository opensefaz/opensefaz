# OpenSefaz - Agent Instructions

## Build & Test Commands

```bash
# Build all (workspace)
cargo build

# Build specific package
cargo build -p nfe-core
cargo build -p nfe-xml
cargo build -p nfe-transport
cargo build -p nfe-cli

# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_validar_cnpj

# Run tests for specific crate
cargo test -p nfe-core
cargo test -p nfe-transport
cargo test -p nfe-xml

# Build documentation site
cd docs && mdbook build
cd docs && mdbook serve --open

# Release build
cargo build --release
```

## Lint & Format

```bash
cargo fmt --check
cargo fmt
cargo clippy -- -D warnings
```

## Project Structure

**Workspace crates:**

| Crate | Description |
|-------|-------------|
| `nfe-core/` | Core types, error handling, config, validations (no dependencies) |
| `nfe-xml/` | XML parsing, signing, validation (depends on nfe-core) |
| `nfe-transport/` | HTTP client, SOAP, SEFAZ communication (depends on nfe-core, nfe-xml) |
| `nfe-cli/` | CLI binary (depends on nfe-core, nfe-transport, nfe-xml) |

**File structure:**
```
nfe-core/src/
  ├── lib.rs       # Entry point
  ├── error.rs     # Error types (Error enum, Result alias)
  ├── config.rs    # Config struct, Ambiente enum
  ├── types.rs     # Status, ConsultaResultado, ChaveAcesso
  └── utils.rs     # CNPJ/CPF validation, formatting helpers

nfe-xml/src/
  ├── lib.rs
  ├── parse.rs     # XML parsing (NFe, InfNFe, Ide, Emit, Dest, etc)
  ├── sign.rs      # XML signing
  └── validate.rs  # XML validation

nfe-transport/src/
  ├── lib.rs
  ├── client.rs    # NfeClient
  ├── soap.rs      # SOAP envelope construction
  └── certificate.rs  # TransportCertificate

nfe-cli/src/
  └── main.rs      # CLI with 7 commands
```

## Key Conventions

- **Rust edition**: 2024
- **License**: MIT
- **Default features**: `sync` enabled by default in nfe-transport
- **Async**: Use `tokio` runtime
- **Error handling**: `thiserror` for custom error types
- **Documentation**: When adding code, update `docs/` accordingly

## Testing Priority

**⚠️ IMPORTANTE: Escreva testes para TODA nova funcionalidade. Pense em todas as possibilidades de execução.**

### Test Checklist

Para cada função/módulo novo, certifique-se de cobrir:

- [ ] **Caso básico**: funciona com entrada válida?
- [ ] **Entrada vazia/nula**: `""`, `None`, Optional não presente?
- [ ] **Tamanho inválido**: mínimo e máximo?
- [ ] **Caracteres inválidos**: letras, símbolos, espaços?
- [ ] **Edge cases**: zeros, valores extremos?
- [ ] **Erros típicos**: os erros comuns são tratados?
- [ ] **Propriedades**: resultado é determinístico?

### Como Rodar Testes

```bash
# Todos os testes
cargo test

# Testes com output (para debug)
cargo test -- --nocapture

# Teste específico
cargo test test_nome

# Por crate
cargo test -p nfe-core
cargo test -p nfe-transport
cargo test -p nfe-xml
```

## Important Gotchas

1. **Certificate files**: Never commit `.pem`, `.pfx`, `.key` files (in `.gitignore`)
2. **Edition**: Uses Rust 2024 (not 2021 default)
3. **Documentation update rule**: When adding new functionality, update `docs/` files
4. **Documentation build**: Must run from `docs/` directory: `cd docs && mdbook build`
5. **OpenSSL**: Use `openssl-vendored` feature for static compilation
6. **CLI global options**: `-c` used by `--certificado`, don't reuse for other args

## CI/CD Pipeline

GitHub Actions (`.github/workflows/ci.yml`) runs on push/PR:
- Build + test on Ubuntu, Windows, macOS
- `cargo clippy -- -D warnings` (warnings as errors)
- `cargo fmt --check`
- `cargo audit` (security audit)

## Documentation

- **Source**: `docs/src/*.md` (mdBook format)
- **View locally**: `cd docs && mdbook serve --open`
- **Documentation update rule**: When adding new features, always update `docs/`
- **IMPORTANT**: Write tests for ALL new functionality. Think about edge cases.

## CLI Commands

The CLI (`nfe`) has 7 commands:

1. `consultar <chave>` - Query NF-e by access key
2. `status` - Check SEFAZ service status
3. `validar <arquivo>` - Validate NF-e XML file
4. `assinar <arquivo> --saida <out>` - Sign XML file
5. `gerar-chave --estado <UF> --cnpj <CNPJ>` - Generate test access key
6. `certificado` - Verify certificate validity
7. `formatar <valor> --tipo <cnpj|cpf|cep>` - Format documents

Global options: `-c/--certificado`, `-s/--senha`, `--cnpj`, `-u/--uf`, `-a/--ambiente`, `-l/--log`

## Publishing

```bash
# Check before publish
cargo publish --dry-run --allow-dirty  # from each crate directory

# Publish to crates.io (when ready)
cd nfe-core && cargo publish
cd ../nfe-xml && cargo publish
cd ../nfe-transport && cargo publish
cd ../nfe-cli && cargo publish
```

## Architecture Notes

- **SEFAZ integration**: Currently uses mocks for SOAP calls (implementation pending)
- **Validations**: CNPJ/CPF/chave validation fully implemented and tested
- **Certificate**: Supports A1 PEM format
- **Client**: NfeClient uses reqwest for HTTP, async/await pattern
- **Features**: `sync` (default), `async`, `openssl-vendored`

## Quick Start Examples

```rust
// Validate CNPJ (nfe-core)
use nfe_core::utils;
assert!(utils::validar_cnpj("12345678000195"));

// Create client (nfe-transport)
use nfe_core::{Config, Ambiente};
use nfe_transport::{NfeClient, TransportCertificate};
let config = Config::new("99999999999999".into(), "SP".into(), Ambiente::Homologacao);
let cert = TransportCertificate::from_pem_file("cert.pem", "senha")?;
let client = NfeClient::new(config, cert)?;

// Query NF-e
let result = client.consultar_por_chave("42150899999999550010000000011234567890").await?;
```

```bash
# CLI usage
nfe --certificado cert.pem --senha 123 --cnpj 99999999999999 consultar 42150899999999550010000000011234567890
nfe formatar 12345678000195 --tipo cnpj
nfe gerar-chave --estado 42
```
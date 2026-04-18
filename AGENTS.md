# OpenSefaz - Agent Instructions

## Build & Test Commands

```bash
# Build all (workspace)
cargo build

# Build specific package
cargo build -p opensefaz-rs
cargo build -p opensefaz-cli

# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_validar_cnpj

# Build documentation site
cd docs && mdbook build
cd docs && mdbook serve --open

# Release build
cargo build --release
```

## Lint & Format

```bash
# Check formatting
cargo fmt --check

# Format code
cargo fmt

# Run clippy (warnings as errors)
cargo clippy -- -D warnings
```

## Project Structure

- **Workspace root**: `/` with `Cargo.toml` defining workspace members
- **SDK library**: `opensefaz-rs/` - main crate with SEFAZ integration logic
  - `src/lib.rs` - Entry point with module exports
  - `src/error.rs` - Error types (Error enum, Result alias)
  - `src/config.rs` - Config struct, Ambiente enum
  - `src/certificate.rs` - Certificado struct for A1 PEM certs
  - `src/nfe.rs` - NfeClient for SEFAZ operations
  - `src/types.rs` - Data types (Status, ConsultaResultado, ChaveAcesso, etc.)
  - `src/utils.rs` - CNPJ/CPF validation, formatting helpers
- **CLI tool**: `opensefaz-cli/` - binary crate using the SDK
  - `src/main.rs` - Clap-based CLI with 7 commands
- **Documentation**: `docs/` - mdBook source (run `mdbook build` to generate)
  - `docs/src/` - 8 markdown files (3,895 lines total)
  - `docs/book/` - Generated HTML (11 pages, 1.7MB)
- **Examples**: `examples/` - shared example files referenced by opensefaz-rs

## Key Conventions

- **Rust edition**: 2024 (workspace-level)
- **License**: MIT only (Apache removed)
- **Default features**: `sync` enabled by default in opensefaz-rs
- **Async**: Use `tokio` runtime, examples require `async` feature
- **Error handling**: `thiserror` for custom error types, `Result<T>` alias in `error.rs`
- **Dependencies**: All shared deps in workspace `Cargo.toml` under `[workspace.dependencies]`

## Important Gotchas

1. **Certificate files**: Never commit `.pem`, `.pfx`, `.key` files (in `.gitignore`)
2. **Edition**: Uses Rust 2024 (not 2021 default)
3. **Examples location**: Examples in `examples/` root, referenced from `opensefaz-rs/Cargo.toml`
4. **Documentation build**: Must run from `docs/` directory: `cd docs && mdbook build`
5. **OpenSSL**: Use `openssl-vendored` feature for static compilation on Windows
6. **CLI global options**: `-c` used by `--certificado`, don't reuse for other args
7. **Pattern matching in CLI**: Use `ref` for PathBuf/String in match arms to avoid partial moves

## CI/CD Pipeline

GitHub Actions (`.github/workflows/ci.yml`) runs on push/PR:
- Build + test on Ubuntu, Windows, macOS
- `cargo clippy -- -D warnings` (warnings as errors)
- `cargo fmt --check`
- `cargo audit` (security audit)
- `cargo publish --dry-run` check

## Testing Notes

- 30+ unit tests in opensefaz-rs
- Tests use mock certificates (no real certs needed)
- Valid CNPJ/CPF test values: `12345678000195`, `99999999999962`, `12345678909`
- Integration tests require SEFAZ webservice implementation (TODO)
- Run docs tests: `cargo test --doc`

## Documentation

- **Source**: `docs/src/*.md` (mdBook format)
  - `SUMMARY.md` - Book index
  - `introduction.md` - Project overview
  - `installation.md` - Installation guide
  - `usage.md` - Usage guide with examples
  - `api.md` - API reference
  - `cli.md` - CLI reference
  - `examples.md` - 8 complete examples
  - `faq.md` - 20+ FAQs
- **Build output**: `docs/book/` (generated HTML, 11 pages)
- **Main doc file**: `docs/DOCUMENTACAO.md` (comprehensive markdown, 22KB)
- **View locally**: `cd docs && mdbook serve --open`
- **Publish**: `cargo install mdbook-ghpages && cd docs && mdbook ghpages`

## CLI Commands

The CLI (`opensefaz`) has 7 commands:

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
cargo publish --dry-run --allow-dirty  # from opensefaz-rs/

# Publish to crates.io (when ready)
cd opensefaz-rs && cargo publish
cd ../opensefaz-cli && cargo publish
```

## Architecture Notes

- **SEFAZ integration**: Currently uses mocks for SOAP calls (implementation pending)
- **Validations**: CNPJ/CPF/chave validation fully implemented and tested
- **Certificate**: Supports A1 PEM format, A3 requires additional implementation
- **CLI**: Uses `clap` with derive macros, global options for cert/cnpj/ambiente
- **Client**: NfeClient uses reqwest for HTTP, async/await pattern
- **Features**: `sync` (default), `async`, `openssl-vendored`

## Quick Start Examples

```rust
// Validate CNPJ
use opensefaz_rs::utils;
assert!(utils::validar_cnpj("12345678000195"));

// Create client
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};
let config = Config::new("99999999999999".into(), "SP".into(), Ambiente::Homologacao);
let cert = Certificado::from_pem_file("cert.pem", "senha")?;
let client = NfeClient::new(config, cert)?;

// Query NF-e
let result = client.consultar_por_chave("42150899999999999999550010000000011234567890").await?;
```

```bash
# CLI usage
opensefaz --certificado cert.pem --senha 123 --cnpj 99999999999999 consultar 42150899999999999999550010000000011234567890
opensefaz formatar 12345678000195 --tipo cnpj
opensefaz gerar-chave --estado 42
```

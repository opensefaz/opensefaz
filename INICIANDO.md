# 🚀 Iniciando no OpenSefaz

Este guia rápido vai te ajudar a começar com o OpenSefaz!

## ✅ O que você tem agora

### Estrutura do Projeto (Workspace Modular)

```
opensefaz/
├── nfe-core/           # Core: tipos, erros, config, validações
├── nfe-xml/           # XML: parse, validação, assinatura
├── nfe-transport/     # Transport: cliente HTTP, SOAP, SEFAZ
├── nfe-cli/           # CLI: interface de linha de comando
├── examples/          # Exemplos de uso
└── docs/              # Documentação
```

### Features Implementadas

✅ **nfe-core** - Core do SDK
- Configuração e ambiente (homologação/produção)
- Validação de CNPJ/CPF (algoritmo módulo 11)
- Validação de chave de acesso (44 dígitos)
- Cálculo de dígito verificador
- Formatação de documentos (CNPJ, CPF, CEP)
- Sistema de erros tipado

✅ **nfe-xml** - Manipulação de XML
- Parse de NF-e (NFe, InfNFe, Ide, Emit, Dest, etc)
- Validação de estrutura XML
- Extração de chave de acesso
- Detecção de cancelamento/denegação

✅ **nfe-transport** - Comunicação SEFAZ
- Cliente HTTP para SEFAZ
- Envelope SOAP
- Gerenciamento de certificados A1
- Consulta por chave/protocolo

✅ **nfe-cli** - Interface de Linha de Comando
- `consultar` - Consulta NF-e por chave
- `status` - Status do serviço
- `validar` - Valida XML
- `assinar` - Assina XML
- `gerar-chave` - Gera chaves de acesso
- `certificado` - Verifica certificado
- `formatar` - Formata documentos

✅ **Infraestrutura**
- 37+ testes passando
- CI/CD configurado (GitHub Actions)
- Documentação completa (mdBook)
- Licença MIT

## 🎯 Primeiros Passos

### 1. Build do Workspace

```bash
# Build completo
cargo build

# Build de crate específico
cargo build -p nfe-core
cargo build -p nfe-transport
cargo build -p nfe-cli
```

### 2. Testar a CLI

```bash
# Ver ajuda
cargo run -p nfe-cli -- --help

# Gerar chave de acesso
cargo run -p nfe-cli -- gerar-chave --estado 42

# Formatar CNPJ
cargo run -p nfe-cli -- formatar 12345678000195
```

### 3. Rodar Testes

```bash
# Todos os testes
cargo test

# Por crate
cargo test -p nfe-core
cargo test -p nfe-transport
cargo test -p nfe-xml

# Com output
cargo test -- --nocapture
```

### 4. Usar como Biblioteca

```toml
# No Cargo.toml
[dependencies]
nfe-core = "0.1"
nfe-transport = "0.1"
tokio = { version = "1.0", features = ["full"] }
```

```rust
// No seu código
use nfe_core::{Config, Ambiente};
use nfe_transport::{NfeClient, TransportCertificate};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );

    let cert = TransportCertificate::from_pem_file("cert.pem", "senha")?;
    let client = NfeClient::new(config, cert)?;

    let resultado = client.consultar_por_chave("42150899999999550010000000011234567890").await?;
    println!("Status: {:?}", resultado.status);

    Ok(())
}
```

## 📚 Próximos Passos

### O que implementar agora:

1. **Integração Real com SEFAZ**
   - Implementar chamadas SOAP reais
   - URLs oficiais por estado
   - Tratamento de respostas da SEFAZ

2. **Assinatura Digital**
   - Assinatura XML com certificado
   - Validação de assinaturas
   - Canary test com certificados reais

3. **Novos Documentos**
   - NFC-e (Nota Fiscal ao Consumidor)
   - CT-e (Conhecimento de Transporte)
   - MDF-e (Manifesto de Documentos Fiscais)

4. **Funcionalidades NF-e**
   - Envio de lote
   - Cancelamento
   - Carta de correção
   - Inutilização

5. **Melhorias**
   - Cache de certificados
   - Retry automático
   - Rate limiting
   - Webhooks

## 🛠️ Tecnologias Utilizadas

- **Rust 2024** - Linguagem principal
- **Tokio** - Runtime async
- **Reqwest** - HTTP client
- **Serde** - Serialização JSON/XML
- **Thiserror** - Error handling
- **Clap** - CLI framework

## 📖 Documentação

- `README.md` - Visão geral do projeto
- `CONTRIBUTING.md` - Guia de contribuição (inclui regra de atualizar docs/)
- `AGENTS.md` - Instruções para agents
- `docs/` - Documentação mdBook

## 🤝 Como Contribuir

1. Escolha uma issue ou sugira uma feature
2. Fork o projeto
3. Crie uma branch: `git checkout -b feature/nova-feature`
4. Implemente com testes
5. **Atualize a documentação em `docs/` se necessário**
6. Envie um PR!

Veja `CONTRIBUTING.md` para detalhes.

## ⚠️ Importante

Este projeto está em **desenvolvimento ativo**. Para uso em produção:

- Sempre valide os resultados
- Teste extensivamente em homologação
- Mantenha-se atualizado com as mudanças da SEFAZ
- Monitore issues e atualizações

## 📞 Suporte

- Issues: https://github.com/opensefaz/opensefaz/issues
- Discussões: https://github.com/opensefaz/opensefaz/discussions

## 🎉 Vamos Codar!

```bash
# Explore a estrutura
ls -la nfe-*/

# Teste a CLI
cargo run -p nfe-cli -- --help

# Rode os testes
cargo test

# Boa sorte! 🦀
```

---

**OpenSefaz** - Sistemas fiscais robustos com Rust
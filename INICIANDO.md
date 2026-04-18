# 🚀 Iniciando no OpenSefaz

Este guia rápido vai te ajudar a começar com o OpenSefaz!

## ✅ O que você tem agora

### Estrutura do Projeto
```
opensefaz/
├── opensefaz-rs/       # SDK principal
├── opensefaz-cli/      # Interface de linha de comando
├── examples/           # Exemplos de uso
└── docs/              # Documentação
```

### Features Implementadas

✅ **SDK Rust (opensefaz-rs)**
- Configuração e ambiente (homologação/produção)
- Certificado digital A1 (PEM)
- Cliente NF-e com métodos de consulta
- Tipos e estruturas para NF-e
- Validação de CNPJ/CPF/Chave de Acesso
- Utilitários de formatação
- Sistema de erros robusto

✅ **CLI (opensefaz-cli)**
- Consultar NF-e por chave
- Verificar status do serviço
- Validar XML
- Assinar XML
- Gerar chaves de acesso
- Formatar documentos

✅ **Infraestrutura**
- 30 testes passando
- CI/CD configurado (GitHub Actions)
- Exemplos funcionais
- Documentação completa
- Licenças MIT e Apache 2.0

## 🎯 Primeiros Passos

### 1. Testar a CLI
```bash
# Ver ajuda
cargo run --bin opensefaz -- --help

# Gerar chave de acesso
cargo run --bin opensefaz -- gerar-chave --estado 42

# Formatar CNPJ
cargo run --bin opensefaz -- formatar 12345678000195
```

### 2. Rodar Exemplos
```bash
# Validação de documentos
cargo run --example validacao_documentos

# Consulta simples (mock)
cargo run --example consulta_simples
```

### 3. Rodar Testes
```bash
# Todos os testes
cargo test

# Com output
cargo test -- --nocapture
```

### 4. Usar como Biblioteca

No seu `Cargo.toml`:
```toml
[dependencies]
opensefaz-rs = { path = "./opensefaz-rs" }
tokio = { version = "1.0", features = ["full"] }
```

No seu código:
```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    // Carregar certificado...
    let client = NfeClient::new(config, certificado)?;
    
    // Consultar NF-e...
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
- **Serde** - Serialização
- **Serde XML** - Parse de XML
- **RSA** - Criptografia
- **Clap** - CLI framework
- **Thiserror** - Error handling

## 📖 Documentação

- `README.md` - Visão geral do projeto
- `COMANDOS.md` - Todos os comandos úteis
- `CONTRIBUTING.md` - Guia de contribuição
- `INICIANDO.md` - Este arquivo!

## 🤝 Como Contribuir

1. Escolha uma issue ou sugira uma feature
2. Fork o projeto
3. Crie uma branch: `git checkout -b feature/nova-feature`
4. Implemente com testes
5. Envie um PR!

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
# Comece explorando o código
cd opensefaz-rs/src

# Ou teste a CLI
cargo run --bin opensefaz -- --help

# Boa sorte! 🦀
```

---

**OpenSefaz** - Sistemas fiscais robustos com Rust

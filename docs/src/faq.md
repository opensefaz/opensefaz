# FAQ - Perguntas Frequentes

## Geral

### O que é OpenSefaz?

OpenSefaz é um SDK escrito em Rust para integração com os sistemas da SEFAZ, permitindo emissão, consulta e gerenciamento de documentos fiscais eletrônicos (NF-e, NFC-e, CT-e) de forma segura e performática.

### É gratuito?

Sim! OpenSefaz é open-source sob as licenças MIT e Apache 2.0. Você pode usar gratuitamente em projetos comerciais.

### Por que Rust?

Rust oferece:
- **Segurança**: Sem segfaults ou data races
- **Performance**: Comparável a C/C++
- **Confiabilidade**: Erros são pegos em compile-time
- **Concorrência**: Async/await nativo

### Qual a diferença entre homologação e produção?

- **Homologação**: Ambiente de testes, dados fictícios, sem valor fiscal
- **Produção**: Ambiente real, documentos com valor fiscal válido

## Instalação

### Preciso de OpenSSL?

Depende do uso:
- **Validações (CNPJ, CPF, chave)**: Não precisa
- **Certificado digital/HTTPS**: Sim, ou use `openssl-vendored`

### Como instalo no Windows?

```toml
[dependencies]
opensefaz-rs = { version = "0.1", features = ["openssl-vendored"] }
```

Isso compila OpenSSL estaticamente, evitando instalação manual.

### Funciona em ARM (Raspberry Pi, M1)?

Sim! Rust compila para múltiplas arquiteturas:
```bash
# Para Apple Silicon
rustup target add aarch64-apple-darwin
cargo build --target aarch64-apple-darwin

# Para Raspberry Pi
rustup target add armv7-unknown-linux-gnueabihf
cargo build --target armv7-unknown-linux-gnueabihf
```

## Certificado Digital

### Preciso de certificado para usar?

Depende:
- **Validações**: Não precisa
- **Consultas reais à SEFAZ**: Sim, obrigatório
- **Assinatura de XML**: Sim, obrigatório

### Qual tipo de certificado?

- **A1**: Arquivo PEM/PFX (recomendado para servidores)
- **A3**: Hardware/token (mais seguro, requer biblioteca adicional)

OpenSefaz suporta certificado A1 no formato PEM.

### Como obtenho um certificado?

Certificadoras credenciadas:
- Serasa
- SPC
- Certisign
- Caixa
- Receita Federal

Custo: R$ 100-300/ano para A1

### Posso usar certificado de teste?

Sim! Para homologação, use certificados de teste. Algumas SEFAZ fornecem.

### Onde armazenar a senha?

**NUNCA** armazene no código! Use:

```rust
// ✅ Variável de ambiente
let senha = std::env::var("CERT_SENHA")?;

// ✅ Secret manager (AWS, GCP, Azure)
let senha = get_secret("cert-senha")?;

// ✅ Arquivo seguro (chmod 600)
let senha = std::fs::read_to_string("/secure/senha.txt")?;
```

## Uso

### Funciona em produção?

Parcialmente:
- ✅ Validações (CNPJ, CPF, chave): Prontas
- ⚠️ Consultas SEFAZ: Precisa implementar SOAP real
- ⚠️ Assinatura XML: Em desenvolvimento

### Quais estados são suportados?

A estrutura suporta todos. URLs específicas por estado precisam ser implementadas.

### Como consulto uma NF-e?

```rust
let resultado = client
    .consultar_por_chave("42150899999999999999550010000000011234567890")
    .await?;
```

### Como assino um XML?

Recurso em desenvolvimento. Atualmente:
```rust
let xml_assinado = client.assinar_xml(&xml)?;
```

Implementação real de assinatura digital está em andamento.

### Posso usar em sistemas concurrentes?

Sim! Rust garante thread-safety:

```rust
use std::sync::Arc;

let client = Arc::new(NfeClient::new(config, cert)?);
let client1 = Arc::clone(&client);
let client2 = Arc::clone(&client);
```

### Como faço retry automático?

Use a configuração:
```rust
let config = Config::new(...)
    .with_retry(true, 5); // 5 tentativas
```

Ou implemente manualmente (veja [Exemplos](examples.md)).

## Performance

### Qual a performance?

- **Validação CNPJ**: ~1μs (1 milhão/segundo)
- **Validação CPF**: ~1μs
- **Consulta rede**: Depende da SEFAZ (geralmente 1-5s)

### É mais rápido que outras linguagens?

Sim! Rust é:
- 10-50x mais rápido que Python/Node.js
- 2-5x mais rápido que Java/C#
- Comparável a C/C++

### Consome muita memória?

Não! Rust é eficiente:
- **Biblioteca**: ~5MB em memória
- **CLI**: ~10MB
- Sem garbage collector

## Segurança

### É seguro?

Sim! Rust garante:
- Sem buffer overflows
- Sem use-after-free
- Sem data races
- Type safety

### Posso armazenar certificados no código?

**NÃO!** Nunca:
```rust
// ❌ NUNCA faça isso
let senha = "123456";
```

Sempre use variáveis de ambiente ou secret managers.

### Os dados são criptografados?

- **Em trânsito**: Sim, HTTPS com TLS
- **Em repouso**: Implemente no seu sistema

### Tem auditoria de segurança?

Use `cargo-audit`:
```bash
cargo install cargo-audit
cargo audit
```

## Contribuição

### Posso contribuir?

Sim! Contribuições são bem-vindas:
- 🐛 Reportar bugs
- 💡 Sugerir features
- 📝 Melhorar docs
- 💻 Enviar PRs

### Como contribuo?

1. Fork o projeto
2. Crie branch: `git checkout -b feature/nova`
3. Implemente com testes
4. Envie PR

Veja [CONTRIBUTING.md](CONTRIBUTING.md).

### Tem roadmap?

Sim! Próximas features:
- [ ] Integração SOAP real
- [ ] Assinatura digital completa
- [ ] NFC-e
- [ ] CT-e
- [ ] Cancelamento de NF-e

## Troubleshooting

### Erro: "certificado expirado"

Verifique a validade:
```rust
if !cert.esta_valido() {
    println!("Venceu em: {:?}", cert.validade_fim);
}
```

Renove o certificado ou use um válido.

### Erro: "chave inválida"

Chave deve ter 44 dígitos:
```rust
if !ChaveAcesso::validar(chave) {
    println!("Chave: {} dígitos", chave.len());
}
```

### Erro: "SEFAZ offline"

Verifique:
1. Internet
2. Ambiente (homologação/produção)
3. Status real da SEFAZ

### Build falhando com OpenSSL

Instale OpenSSL ou use:
```toml
opensefaz-rs = { version = "0.1", features = ["openssl-vendored"] }
```

## Suporte

### Onde tiro dúvidas?

- **GitHub Issues**: Bugs e features
- **GitHub Discussions**: Dúvidas gerais
- **Documentação**: Veja este livro

### Tem suporte comercial?

Ainda não, mas você pode:
- Contratar consultoria de desenvolvedores
- Contribuir para o projeto
- Patrocinar o desenvolvimento

### Como reportar bugs?

No GitHub:
```markdown
**Descrição:** O que acontece
**Esperado:** O que deveria acontecer
**Passos:** Como reproduzir
**Ambiente:** OS, Rust version, etc.
```

### Como sugiro features?

Use GitHub Discussions ou Issues:
```markdown
**Feature:** O que quer
**Motivo:** Por que precisa
**Exemplo:** Como usaria
```

## Licença

### Posso usar comercialmente?

Sim! Licenças MIT e Apache 2.0 permitem uso comercial.

### Preciso abrir meu código?

Não! Você pode usar em projetos proprietários.

### Preciso dar créditos?

É apreciador, mas não obrigatório.

### Posso modificar?

Sim! Mas mantenha o aviso de copyright original.

---

**Mais dúvidas?** [Abra uma issue](https://github.com/opensefaz/opensefaz/issues)

# Guia de Publicação da Documentação

Este guia mostra como gerar e publicar a documentação do OpenSefaz.

## Opção 1: Site Local com mdBook

### Instalar mdBook

```bash
cargo install mdbook
```

### Gerar e Visualizar

```bash
cd docs
mdbook serve --open
```

Isso vai:
- Gerar o site na pasta `book/`
- Abrir no navegador automaticamente
- Recarregar automaticamente ao editar arquivos

### Build Estático

```bash
cd docs
mdbook build
```

O site estático estará em `docs/book/`

### Deploy para GitHub Pages

```bash
# Instalar mdbook-ghpages
cargo install mdbook-ghpages

# Deploy
cd docs
mdbook ghpages
```

## Opção 2: Docs.rs (Automático)

A documentação da API é gerada automaticamente no [docs.rs](https://docs.rs) quando você publica no crates.io.

### Publicar no Crates.io

```bash
# Login (uma vez)
cargo login <seu-token>

# Publicar SDK
cd opensefaz-rs
cargo publish

# Publicar CLI
cd ../opensefaz-cli
cargo publish
```

A documentação estará em: `https://docs.rs/opensefaz-rs`

## Opção 3: README como Documentação

O `README.md` já serve como documentação inicial. Mantenha-o atualizado!

## Opção 4: GitHub Wiki

A Wiki do GitHub pode ser usada para documentação colaborativa:

```bash
# Clonar wiki
git clone https://github.com/opensefaz/opensefaz.wiki.git
cd opensefaz.wiki

# Adicionar páginas
echo "# Home" > Home.md
git add .
git commit -m "Initial wiki"
git push
```

## Estrutura da Documentação

```
docs/
├── book.toml              # Configuração do mdBook
├── DOCUMENTACAO.md        # Documentação completa em Markdown
└── src/
    ├── SUMMARY.md         # Índice do livro
    ├── introduction.md    # Introdução
    ├── installation.md    # Instalação
    ├── usage.md           # Guia de uso
    ├── api.md             # API Reference
    ├── cli.md             # CLI Reference
    ├── examples.md        # Exemplos
    └── faq.md             # FAQ
```

## Boas Práticas

### 1. Mantenha Atualizado

Sempre que adicionar uma feature:
- Atualize o guia de uso
- Adicione exemplos
- Atualize a API reference

### 2. Use Exemplos Reais

```rust
// ❌ Ruim
let x = 5;

// ✅ Bom
let config = Config::new(
    "99999999999999".to_string(),
    "SP".to_string(),
    Ambiente::Homologacao,
);
```

### 3. Documente Erros Comuns

```rust
// Exemplo com tratamento de erro
match client.consultar_por_chave(chave).await {
    Ok(r) => println!("Sucesso!"),
    Err(Error::ChaveAcessoInvalida(_)) => {
        eprintln!("Chave deve ter 44 dígitos");
    }
    Err(e) => eprintln!("Erro: {}", e),
}
```

### 4. Screenshots e Diagramas

Use ferramentas como:
- **Mermaid**: Diagramas em Markdown
- **Draw.io**: Diagramas visuais
- **Screenshot**: CLI em ação

## Verificando a Documentação

### Links Quebrados

```bash
cargo install mdbook-linkcheck

# Adicionar ao book.toml
[output.linkcheck]
```

### Testar Exemplos de Código

```bash
cargo test --doc
```

### Revisão

Sempre revise:
- [ ] Ortografia e gramática
- [ ] Links funcionais
- [ ] Exemplos compilam
- [ ] Screenshots atualizados

## Automação com CI/CD

### GitHub Actions

Crie `.github/workflows/docs.yml`:

```yaml
name: Deploy Docs

on:
  push:
    branches: [ main ]

jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v4
    
    - name: Install Rust
      uses: dtolnay/rust-action@stable
    
    - name: Install mdbook
      run: cargo install mdbook
    
    - name: Build docs
      run: |
        cd docs
        mdbook build
    
    - name: Deploy to GitHub Pages
      uses: peaceiris/actions-gh-pages@v3
      with:
        github_token: ${{ secrets.GITHUB_TOKEN }}
        publish_dir: ./docs/book
```

## Métricas de Qualidade

### Checklist

- [ ] Todas as features documentadas
- [ ] Exemplos para cada função principal
- [ ] FAQ com dúvidas comuns
- [ ] Guia de instalação claro
- [ ] API reference completa
- [ ] Links funcionando
- [ ] Screenshots atualizados

### Feedback

Colete feedback dos usuários:
- Issues no GitHub
- Discussions
- Pesquisas de satisfação

## Ferramentas Úteis

### mdBook Plugins

```bash
# Busca no texto
cargo install mdbook-search

# Links verificação
cargo install mdbook-linkcheck

# Include de arquivos
cargo install mdbook-include

# Diagramas Mermaid
cargo install mdbook-mermaid
```

### Validação

```bash
# Verificar links
mdbook linkcheck

# Verificar ortografia
cargo install cargo-spellcheck
cargo spellcheck
```

## Publicação Contínua

Configure deploy automático:

1. **GitHub Actions** para GitHub Pages
2. **docs.rs** automático ao publicar no crates.io
3. **Netlify/Vercel** para sites customizados

## Exemplo de Workflow Completo

```bash
# 1. Atualizar documentação
cd docs/src
# Editar arquivos...

# 2. Testar exemplos
cd ../..
cargo test --doc

# 3. Gerar site
cd docs
mdbook build

# 4. Verificar links
mdbook linkcheck

# 5. Commit
git add .
git commit -m "docs: atualiza guia de instalação"
git push

# 6. Publicar (se necessário)
cd ../opensefaz-rs
cargo publish
```

---

**Documentação é tão importante quanto o código!** 📚

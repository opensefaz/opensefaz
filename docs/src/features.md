# Feature Flags

O `nfe-transport` usa feature flags do Cargo para permitir que você compile apenas o que precisa, evitando dependências desnecessárias e controlando o comportamento em tempo de compilação.

## Por que feature flags?

Em integrações fiscais, dois aspectos variam bastante entre projetos:

1. **Modelo de execução** — alguns sistemas usam async (servidores web, por exemplo), outros usam chamadas síncronas bloqueantes (scripts, CLIs, workers simples).
2. **Ambiente SEFAZ** — durante o desenvolvimento usa-se homologação; em produção, o ambiente real. Compilar apenas o ambiente necessário evita que código de produção acidentalmente acesse homologação, e vice-versa.

As feature flags tornam essas escolhas **explícitas e verificadas em tempo de compilação**.

---

## Tabela de Features

| Feature | Default | Descrição |
|---------|---------|-----------|
| `blocking` | ✅ | API síncrona/bloqueante via `reqwest::blocking` |
| `async-tokio` | ❌ | API assíncrona via `tokio` |
| `sefaz-homologacao` | ✅ | Habilita o ambiente de homologação (testes) |
| `sefaz-producao` | ❌ | Habilita o ambiente de produção (fiscal real) |
| `openssl-vendored` | ❌ | Compila OpenSSL estaticamente (útil no Windows) |

> **Importante:** Pelo menos uma das features de ambiente (`sefaz-homologacao` ou `sefaz-producao`) deve estar habilitada. Caso contrário, o projeto não compila — o compilador emite um erro claro indicando qual feature está faltando.

---

## `blocking`

**O que é:** Habilita os métodos síncronos do `NfeClient`, que bloqueiam a thread até a resposta chegar. Usa internamente `reqwest::blocking`.

**Por que usar:** Ideal para CLIs, scripts, workers simples ou qualquer contexto onde um runtime async como Tokio não está disponível ou não é desejado.

**Métodos habilitados:**
- `NfeClient::enviar_xml`
- `NfeClient::cancelar_evento`
- `NfeClient::consultar_protocolo`

**Como habilitar:**

```toml
[dependencies]
nfe-transport = "0.1"  # blocking é o default
```

Ou explicitamente:

```toml
[dependencies]
nfe-transport = { version = "0.1", features = ["blocking"] }
```

**Exemplo de uso:**

```rust
use nfe_transport::NfeClient;

let protocolo = client.consultar_protocolo("42150899999999550010000000011234567890")?;
println!("Protocolo: {:?}", protocolo);
```

---

## `async-tokio`

**O que é:** Habilita os métodos assíncronos do `NfeClient`, que retornam `Future` e requerem um executor como o Tokio.

**Por que usar:** Indispensável para aplicações que já usam `#[tokio::main]` ou qualquer runtime async, como servidores web (Axum, Actix), workers assíncronos ou a própria `nfe-cli`.

**Métodos habilitados:**
- `NfeClient::consultar_por_chave`
- `NfeClient::consultar_status_servico`

**Como habilitar:**

```toml
[dependencies]
nfe-transport = { version = "0.1", features = ["async-tokio"] }
tokio = { version = "1.0", features = ["full"] }
```

**Exemplo de uso:**

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let resultado = client.consultar_por_chave("42150899999999550010000000011234567890").await?;
    println!("Status: {:?}", resultado.status);
    Ok(())
}
```

**Nota:** A `nfe-cli` habilita `async-tokio` explicitamente porque usa `#[tokio::main]`.

---

## `sefaz-homologacao`

**O que é:** Habilita suporte ao ambiente de **homologação** da SEFAZ — o ambiente de testes oficial, onde documentos fiscais não têm valor legal.

**Por que usar:** Todo desenvolvimento e validação deve ser feito em homologação antes de ir a produção. Ao habilitar apenas esta feature, fica impossível em tempo de compilação direcionar requisições ao ambiente de produção.

**Comportamento:** Quando ativo, o `NfeClient` aceita `Ambiente::Homologacao` e direciona as URLs para os endpoints de homologação (`tpAmb=2`).

**Como habilitar:**

```toml
[dependencies]
nfe-transport = "0.1"  # sefaz-homologacao é o default
```

Ou explicitamente:

```toml
[dependencies]
nfe-transport = { version = "0.1", features = ["sefaz-homologacao"] }
```

---

## `sefaz-producao`

**O que é:** Habilita suporte ao ambiente de **produção** da SEFAZ — o ambiente real, onde documentos fiscais têm validade jurídica.

**Por que usar:** Em sistemas em produção, esta feature deve ser habilitada no lugar (ou junto) de `sefaz-homologacao`. Separar os ambientes via feature flags reduz o risco de emitir documentos reais acidentalmente durante o desenvolvimento.

**Comportamento:** Quando ativo, o `NfeClient` aceita `Ambiente::Producao` e direciona as URLs para os endpoints de produção (`tpAmb=1`).

**Como habilitar:**

```toml
[dependencies]
nfe-transport = { version = "0.1", default-features = false, features = ["blocking", "sefaz-producao"] }
```

> **Atenção:** Ao usar `sefaz-producao`, documentos enviados têm **validade fiscal real**. Use apenas em sistemas homologados pela SEFAZ.

---

## Combinações Comuns

### Desenvolvimento (padrão)

Apenas homologação, API bloqueante:

```toml
nfe-transport = "0.1"
# Equivalente a: features = ["blocking", "sefaz-homologacao"]
```

### Aplicação async em desenvolvimento

```toml
nfe-transport = { version = "0.1", features = ["async-tokio"] }
tokio = { version = "1.0", features = ["full"] }
```

### Aplicação async em produção

```toml
nfe-transport = { version = "0.1", default-features = false, features = ["async-tokio", "sefaz-producao"] }
tokio = { version = "1.0", features = ["full"] }
```

### Suportar ambos os ambientes (ex.: sistema multi-tenant)

```toml
nfe-transport = { version = "0.1", features = ["async-tokio", "sefaz-producao"] }
# sefaz-homologacao já vem no default
tokio = { version = "1.0", features = ["full"] }
```

### Apenas API bloqueante em produção

```toml
nfe-transport = { version = "0.1", default-features = false, features = ["blocking", "sefaz-producao"] }
```

### Build estático (Windows / ambientes sem OpenSSL)

```toml
nfe-transport = { version = "0.1", features = ["openssl-vendored"] }
```

---

## Erro de Compilação: Nenhum Ambiente Habilitado

Se nenhuma feature de ambiente estiver habilitada, o compilador emite:

```
error: Pelo menos uma feature de ambiente SEFAZ deve ser habilitada: 'sefaz-homologacao' ou 'sefaz-producao'
```

**Solução:** Adicione ao menos uma das features ao seu `Cargo.toml`:

```toml
nfe-transport = { version = "0.1", features = ["sefaz-homologacao"] }
```

---

## Verificando as Features Ativas

Para inspecionar quais features estão compiladas no seu projeto:

```bash
cargo tree -e features -p nfe-transport
```

Para compilar com features específicas:

```bash
cargo build --no-default-features --features "async-tokio,sefaz-producao"
cargo test --features "async-tokio,sefaz-homologacao"
```

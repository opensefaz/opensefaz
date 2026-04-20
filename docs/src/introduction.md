# Introdução

## O que é OpenSefaz?

**OpenSefaz** é um SDK completo escrito em Rust para integração com os sistemas da SEFAZ (Secretaria da Fazenda), permitindo a emissão, consulta e gerenciamento de documentos fiscais eletrônicos brasileiros de forma segura e performática.

## Por que Rust?

Rust foi escolhido por oferecer:

- **Segurança de memória**: Sem segfaults, buffer overflows ou data races
- **Performance**: Comparável a C/C++, muito superior a linguagens com GC
- **Confiabilidade**: Sistema de tipos forte previne erros em tempo de compilação
- **Concorrência**: Async/await nativo para operações de rede eficientes
- **Tooling**: Cargo, rustfmt, clippy - as melhores ferramentas do mercado

## Para quem é?

- **Desenvolvedores Rust** que precisam integrar com NF-e, NFC-e, CT-e
- **Empresas** que buscam performance e segurança em sistemas fiscais
- **Contribuidores** que querem um projeto open-source robusto

## Arquitetura - Crates Modulares

O projeto é dividido em 4 crates principais:

### nfe-core

Core do SDK com tipos básicos, erros e validações:

```
nfe-core/
├── error.rs       # Sistema de erros tipados
├── config.rs      # Config, Ambiente
├── types.rs       # Status, ConsultaResultado, ChaveAcesso
└── utils.rs       # Validação CNPJ/CPF, formatação
```

**Dependências**: Nenhuma (self-contained)

### nfe-xml

Manipulação de XML NF-e:

```
nfe-xml/
├── parse.rs       # Parse de NFe, InfNFe, Ide, Emit, Dest, etc
├── sign.rs        # Assinatura digital XML
└── validate.rs    # Validação de estrutura XML
```

**Dependências**: nfe-core

### nfe-transport

Camada de transporte para comunicação com SEFAZ:

```
nfe-transport/
├── client.rs      # NfeClient para consultas
├── soap.rs        # Construção de envelopes SOAP
└── certificate.rs # TransportCertificate
```

**Dependências**: nfe-core, nfe-xml

### nfe-cli

Interface de linha de comando:

```
nfe-cli/
└── main.rs        # Comandos: consultar, status, validar, etc
```

**Dependências**: nfe-core, nfe-transport, nfe-xml

## Principais Features

### ✅ nfe-core - Core

- Validação de CNPJ com algoritmo do módulo 11
- Validação de CPF com dígitos verificadores
- Validação de chaves de acesso (44 dígitos)
- Cálculo automático de dígito verificador
- Formatação de CNPJ, CPF, CEP

### ✅ nfe-xml - XML

- Parse completo de NF-e (NFe, InfNFe, Ide, Emit, etc)
- Validação de estrutura XML
- Extração de chave de acesso do XML
- Detecção de NF-e cancelada/denegada

### ✅ nfe-transport - Transport

- Cliente HTTP para SEFAZ
- Envelope SOAP para serviços
- Gerenciamento de certificados A1
- Consulta por chave de acesso
- Status do serviço

### ✅ nfe-cli - CLI

- Comandos: consultar, status, validar, assinar, gerar-chave, certificado, formatar
- Interface amigável e intuitiva
- Logs configuráveis
- Output formatado

## Exemplo Rápido

```rust
use nfe_core::{Config, Ambiente};
use nfe_transport::{NfeClient, TransportCertificate};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configurar
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );

    // Carregar certificado
    let cert = TransportCertificate::from_pem_file("./cert.pem", "senha")?;

    // Criar cliente
    let client = NfeClient::new(config, cert)?;

    // Consultar NF-e
    let resultado = client
        .consultar_por_chave("42150899999999550010000000011234567890")
        .await?;

    println!("Status: {:?}", resultado.status);
    Ok(())
}
```

## Próximos Passos

1. **[Instalação](installation.md)** - Instale o OpenSefaz no seu projeto
2. **[Guia de Uso](usage.md)** - Aprenda a usar as principais features
3. **[Exemplos](examples.md)** - Veja casos de uso reais

## Contribuindo

OpenSefaz é open-source! Contribuições são bem-vindas:

- 🐛 Reporte bugs
- 💡 Sugira features
- 📝 Melhore a documentação (e atualize `docs/` ao fazer código!)
- 💻 Envie PRs

Veja o [guia de contribuição](../CONTRIBUTING.md) para detalhes.

## Licença

Licensed under MIT License

---

**Vamos começar?** → [Instalação](installation.md)
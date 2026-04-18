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

## Principais Features

### ✅ Validações Fiscais
- Validação de CNPJ com algoritmo do módulo 11
- Validação de CPF com dígitos verificadores
- Validação de chaves de acesso (44 dígitos)
- Cálculo automático de dígito verificador

### ✅ Certificado Digital
- Suporte a certificado A1 (formato PEM)
- Validação de validade e vencimento
- Carregamento seguro de chaves
- Verificação de proximidade de vencimento

### ✅ NF-e (Nota Fiscal Eletrônica)
- Consulta por chave de acesso
- Consulta por protocolo
- Status do serviço
- Estruturas completas do leiaute
- Validação de XML

### ✅ CLI Completa
- Comandos para todas operações principais
- Interface amigável e intuitiva
- Logs configuráveis
- Output formatado

### ✅ Utilitários
- Formatação de CNPJ, CPF, CEP
- Geração de números aleatórios
- Helpers para XML
- Funções de validação diversas

## Arquitetura

O projeto é dividido em dois crates principais:

### opensefaz-rs (SDK)

Biblioteca principal com toda a lógica de negócio:

```
opensefaz-rs/
├── error.rs       # Sistema de erros
├── config.rs      # Configuração e ambiente
├── certificate.rs # Certificado digital
├── nfe.rs         # Cliente NF-e
├── types.rs       # Tipos e structs
└── utils.rs       # Utilitários
```

### opensefaz-cli (CLI)

Interface de linha de comando que usa o SDK:

```bash
opensefaz consultar 42150899999999999999550010000000011234567890
opensefaz status
opensefaz validar nfe.xml
```

## Estado do Projeto

### ✅ Pronto para uso
- Validações de CNPJ/CPF/Chave
- Estrutura de configuração
- Gerenciamento de certificados
- Sistema de erros robusto
- CLI funcional

### 🚧 Em desenvolvimento
- Integração SOAP real com SEFAZ
- Assinatura digital de XML
- URLs oficiais por estado
- Parse de respostas da SEFAZ
- Cancelamento de NF-e
- Carta de correção

## Exemplo Rápido

```rust
use opensefaz_rs::{Config, NfeClient, Certificado, Ambiente};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Configurar
    let config = Config::new(
        "99999999999999".to_string(),
        "SP".to_string(),
        Ambiente::Homologacao,
    );
    
    // Carregar certificado
    let certificado = Certificado::from_pem_file("./cert.pem", "senha")?;
    
    // Criar cliente
    let client = NfeClient::new(config, certificado)?;
    
    // Consultar NF-e
    let resultado = client
        .consultar_por_chave("42150899999999999999550010000000011234567890")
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
- 📝 Melhore a documentação
- 💻 Envie PRs

Veja o [guia de contribuição](CONTRIBUTING.md) para detalhes.

## Licença

Dual-licensed under:
- MIT License
- Apache License 2.0

---

**Vamos começar?** → [Instalação](installation.md)

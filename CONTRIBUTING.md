# Guia de Contribuição - OpenSefaz

Obrigado por considerar contribuir com o OpenSefaz! Este documento fornece diretrizes para contribuir.

## 🎯 Como Contribuir

### 1. Reportar Bugs

- Use o GitHub Issues
- Inclua passos para reproduzir
- Adicione o ambiente (SO, versão do Rust, etc.)

### 2. Sugerir Features

- Discuta em GitHub Discussions primeiro
- Explique o caso de uso
- Descreva o comportamento esperado

### 3. Pull Requests

1. Fork o repositório
2. Crie uma branch:
   ```bash
   git checkout -b feature/minha-feature
   ```
3. **Escreva os testes PRIMEIRO** (veja seção "Escrevendo Testes")
   - Pense em todas as possibilidades de erro
   - Cubra edge cases
4. Implemente a funcionalidade
5. Certifique-se que todos os testes passam:
   ```bash
   cargo test
   cargo clippy -- -D warnings
   cargo fmt --check
   ```
6. Commit seguindo as convenções:
   ```bash
   git commit -m "feat(nfe-core): adiciona validação de CNPJ"
   git commit -m "fix(nfe-xml): corrige parse de XML"
   git commit -m "docs: atualiza README"
   ```
7. Push:
   ```bash
   git push origin feature/minha-feature
   ```
8. Abra o Pull Request

## 📝 Convenções de Código

### Estrutura do Workspace

O projeto é organizado em crates modulares:

```
nfe-core/       # Tipos core, erros, configurações, validações
nfe-xml/       # Parse, validação e assinatura de XML
nfe-transport/ # Camada de transporte, cliente HTTP, SOAP
nfe-cli/       # Interface de linha de comando
```

Ao adicionar funcionalidades, siga a estrutura de crates:
- **nfe-core**: erros, config, types, utils (sem dependências externas)
- **nfe-xml**: parsing, validação, assinatura de XML
- **nfe-transport**: comunicação HTTP, SOAP, cliente SEFAZ
- **nfe-cli**: comandos CLI

### Estilo

- Use `rustfmt` para formatar o código
- Siga as diretrizes do Clippy
- Documente funções públicas com docstrings

### Nomenclatura

- **Variáveis/funções**: `snake_case`
- **Tipos/structs/enum**: `PascalCase`
- **Constantes**: `UPPER_SNAKE_CASE`
- **Traits**: `PascalCase`

### Estrutura de Código

```rust
//! Descrição do módulo

use std::...;

/// Descrição da struct
#[derive(Debug)]
pub struct MinhaStruct {
    pub campo: String,
}

impl MinhaStruct {
    /// Cria uma nova instância
    pub fn new(valor: String) -> Self {
        Self { campo: valor }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exemplo() {
        assert!(true);
    }
}
```

## 🧪 Testes

### Tipos de Testes

- **Unitários**: Testam funções específicas
- **Integração**: Testam módulos completos
- **Documentação**: Exemplos em docstrings

### Escrevendo Testes

**⚠️ REGRA DE OURO: Escreva testes para TODA nova funcionalidade. Pense em várias possibilidades de execução.**

#### Hierarquia de Testes

1. **Unitários**: Testam funções específicas - OBRIGATÓRIO
2. **Edge Cases**: Testam situações limite - OBRIGATÓRIO
3. **Integração**: Testam módulos completos - quando aplicável
4. **Documentação**: Exemplos em docstrings - quando aplicável

#### Como Escrever Bons Testes

```rust
#[cfg(test)]
mod tests {
    use super::*;

    // ✓ Teste básico - caso feliz
    #[test]
    fn test_validar_cnpj_valido() {
        assert!(validar_cnpj("12345678000195"));
    }

    // ✓ Teste de erro - entrada inválida
    #[test]
    fn test_validar_cnpj_invalido_tamanho_errado() {
        assert!(!validar_cnpj("123")); // muito curto
        assert!(!validar_cnpj("12345678901234567890")); // muito longo
    }

    // ✓ Teste de erro - dígitos inválidos
    #[test]
    fn test_validar_cnpj_caracteres_invalidos() {
        assert!(!validar_cnpj("1234567890ABCD")); // letras
        assert!(!validar_cnpj("12345678!@#$")); // especiais
    }

    // ✓ Teste de erro - todos iguais
    #[test]
    fn test_validar_cnpj_todos_digitos_iguais() {
        assert!(!validar_cnpj("11111111111111"));
        assert!(!validar_cnpj("00000000000000"));
    }

    // ✓ Teste edge case - zeros à esquerda
    #[test]
    fn test_validar_cnpj_com_zeros() {
        assert!(validar_cnpj("00000000000100")); // válido mas incomum
    }

    // ✓ Teste de integração - usando a função em contexto
    #[test]
    fn test_formatar_cnpj_apos_validar() {
        let cnpj = "12345678000195";
        if validar_cnpj(cnpj) {
            assert_eq!(formatar_cnpj(cnpj), "12.345.678/0001-95");
        }
    }

    // ✓ Teste de propriedade (property-based testing futuro)
    #[test]
    fn test_calcular_dv_consistente() {
        let chave_sem_dv = "4215089999999955001000000001123456789";
        let dv1 = calcular_digito_verificador(chave_sem_dv);
        let dv2 = calcular_digito_verificador(chave_sem_dv);
        assert_eq!(dv1, dv2); // deve ser determinístico
    }
}
```

#### Checklist de Testes para Cada Função

Antes de enviar PR, verifique:

- [ ] **Caso básico**: função funciona com entrada válida?
- [ ] **Entrada vazia**: `""` ou `None` é tratado?
- [ ] **Tamanho limite**: mínimo e máximo são aceitos?
- [ ] **Caracteres inválidos**: letras, símbolos, espaços?
- [ ] **Edge cases known**: zeros, valores extremos?
- [ ] **Erros comuns**: já testou os erros típicos?
- [ ] **Propriedades**: o resultado é determinístico?
- [ ] **Testes passam**: `cargo test` completa sem falhas?

#### Pensando em "O que pode dar errado?"

Para cada função, antes de implementar, pergunte:

1. **Entrada nula?** → `null`, `None`, `""`
2. **Tamanho inválido?** → muito curto, muito longo
3. **Caracteres inválidos?** → letras, emojis, símbolos
4. **Valores extremos?** → 0, valores máximos, negativos
5. **Encoding?** → UTF-8, acentos, especiais
6. **Concorrência?** → threading, async
7. **Recursos?** → arquivos, rede, memória
8. **Estado?** → mutável vs imutável, races

#### Exemplo: Função de Validação de CNPJ

```rust
/// Valida CNPJ usando algoritmo módulo 11
///
/// # Erros
///
/// Retorna `false` para:
/// - CNPJ com tamanho diferente de 14
/// - Caracteres não numéricos
/// - Dígitos verificadores inválidos
/// - Todos os dígitos iguais (00000000000000)
pub fn validar_cnpj(cnpj: &str) -> bool {
    // IMPLEMENTAÇÃO
}

// TESTES OBRIGATÓRIOS:
// 1. CNPJ válido padrão: "12345678000195" → true
// 2. CNPJ válido outro: "99999999999962" → true
// 3. CNPJ tamanho errado: "123" → false
// 4. CNPJ com letras: "12345678ABCD" → false
// 5. CNPJ DV errado: "12345678000198" → false
// 6. CNPJ todos iguais: "11111111111111" → false
// 7. CNPJ vazio: "" → false (implicitamente por tamanho)
```

## 🔒 Segurança

### Nunca Commitar

- Certificados digitais
- Chaves privadas
- Credenciais
- Arquivos `.pem`, `.pfx`, `.key`
- Arquivos `.env` com dados reais

### Boas Práticas

- Use variáveis de ambiente para dados sensíveis
- Valide todas as entradas
- Log sem dados sensíveis
- Use HTTPS para comunicações

## 🚀 Processo de Review

1. **CI/CD**: Todos os checks devem passar
2. **Review**: Pelo menos 1 approval
3. **Testes**: Coverage adequado
4. **Documentação**: Atualizada se necessário (OBRIGATÓRIO)

## 📌 Tipos de Commit

Seguimos [Conventional Commits](https://www.conventionalcommits.org/):

- `feat`: Nova feature
- `fix`: Correção de bug
- `docs`: Documentação
- `style`: Formatação/cosmético
- `refactor`: Refatoração
- `test`: Adicionar testes
- `chore`: Build/configuração

Exemplo:
```bash
git commit -m "feat(nfe-core): adiciona validação de chave de acesso"
git commit -m "fix(nfe-transport): corrige timeout na consulta"
git commit -m "docs(usage): adiciona exemplo de cancelamento"
```

## 💡 Dicas

1. **Comece pequeno**: Issues marcadas como `good first issue`
2. **Discuta antes**: Para mudanças grandes, discuta primeiro
3. **Teste localmente**: Sempre teste antes de enviar
4. **Mantenha atualizado**: Rebase com a branch main
5. **Seja educado**: Code review é colaborativo
6. **Documente**: Atualize `docs/` ao adicionar código

## 🔗 Links Úteis

- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/)
- [Conventional Commits](https://www.conventionalcommits.org/)
- [mdBook Documentation](https://rust-lang.github.io/mdBook/)

## ❓ Dúvidas?

- Abra uma issue
- Participe das discussions
- Leia a documentação existente

---

**Obrigado por contribuir com o OpenSefaz! 🦀**
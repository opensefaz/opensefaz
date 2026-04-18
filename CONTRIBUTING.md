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
3. Faça suas mudanças
4. Adicione testes (obrigatório para novas features)
5. Certifique-se que todos os testes passam:
   ```bash
   cargo test
   cargo clippy -- -D warnings
   cargo fmt --check
   ```
6. Commit seguindo as convenções:
   ```bash
   git commit -m "feat: adiciona consulta de NF-e"
   git commit -m "fix: corrige validação de CNPJ"
   git commit -m "docs: atualiza README"
   ```
7. Push:
   ```bash
   git push origin feature/minha-feature
   ```
8. Abra o Pull Request

## 📝 Convenções de Código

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

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descritivo() {
        // Arrange
        let input = "valor";
        
        // Act
        let result = funcao(input);
        
        // Assert
        assert_eq!(result, esperado);
    }
}
```

### Rodando Testes

```bash
# Todos os testes
cargo test

# Testes específicos
cargo test test_nome

# Com output
cargo test -- --nocapture

# Coverage (requer cargo-tarpaulin)
cargo tarpaulin --out Html
```

## 📚 Documentação

### Docstrings

```rust
/// Descrição da função
///
/// # Arguments
///
/// * `param1` - Descrição do parâmetro
///
/// # Returns
///
/// Retorna o resultado
///
/// # Example
///
/// ```
/// let result = funcao(param1);
/// ```
pub fn funcao(param1: String) -> Result<()> {
    // implementação
}
```

### Atualizando README

- Adicione exemplos de uso para novas features
- Atualize a lista de features
- Mantenha a documentação sincronizada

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
4. **Documentação**: Atualizada se necessário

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
git commit -m "feat(nfe): adiciona cancelamento de NF-e"
git commit -m "fix(validacao): corrige cálculo do DV"
```

## 💡 Dicas

1. **Comece pequeno**: Issues marcadas como `good first issue`
2. **Discuta antes**: Para mudanças grandes, discuta primeiro
3. **Teste localmente**: Sempre teste antes de enviar
4. **Mantenha atualizado**: Rebase com a branch main
5. **Seja educado**: Code review é colaborativo

## 🔗 Links Úteis

- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/)
- [Conventional Commits](https://www.conventionalcommits.org/)

## ❓ Dúvidas?

- Abra uma issue
- Participe das discussions
- Leia a documentação existente

---

**Obrigado por contribuir com o OpenSefaz! 🦀**

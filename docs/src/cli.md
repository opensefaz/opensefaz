# CLI Reference

A interface de linha de comando (CLI) do OpenSefaz fornece acesso rápido às principais funcionalidades.

## Instalação

### Build Manual

```bash
git clone https://github.com/opensefaz/opensefaz.git
cd opensefaz
cargo build --release -p nfe-cli

# O binário estará em:
./target/release/nfe
```

## Uso Geral

```bash
nfe [OPTIONS] <COMMAND>
```

### Opções Globais

| Opção | Descrição | Padrão |
|-------|-----------|--------|
| `-c, --certificado <ARQUIVO>` | Arquivo de certificado digital | Obrigatório* |
| `-s, --senha <SENHA>` | Senha do certificado | Obrigatório* |
| `--cnpj <CNPJ>` | CNPJ da empresa | Obrigatório* |
| `-u, --uf <UF>` | UF da empresa | `SP` |
| `-a, --ambiente <AMBIENTE>` | Ambiente (homologacao/producao) | `homologacao` |
| `-l, --log <NIVEL>` | Nível de log (trace/debug/info/warn/error) | `info` |
| `-h, --help` | Mostrar ajuda | - |
| `-V, --version` | Mostrar versão | - |

\* Necessário apenas para comandos que acessam a SEFAZ

## Comandos

### 1. `consultar` - Consultar NF-e

Consulta uma NF-e pela chave de acesso.

```bash
nfe \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  consultar 42150899999999550010000000011234567890
```

**Saída:**
```
Consultando NF-e: 42150899999999550010000000011234567890
Status: Autorizado
Motivo: Autorizado o uso da NF-e
```

### 2. `status` - Status do Serviço

Verifica se o serviço da SEFAZ está online.

```bash
nfe \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  status
```

**Saída:**
```
Consultando status do serviço...
Serviço: Online
```

### 3. `validar` - Validar XML

Valida um arquivo XML de NF-e.

```bash
nfe validar nfe.xml
```

**Saída:**
```
XML válido!
Chave: 42.1508.99999999999999.55.001.000000001.1234567890
```

### 4. `assinar` - Assinar XML

Assina um arquivo XML de NF-e com certificado digital.

```bash
nfe \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  assinar nfe.xml --saida nfe-assinada.xml
```

**Saída:**
```
XML assinado com sucesso!
Salvo em: nfe-assinada.xml
```

### 5. `gerar-chave` - Gerar Chave de Acesso

Gera uma chave de acesso de teste.

```bash
nfe gerar-chave --estado 42 --cnpj 99999999999999
```

**Saída:**
```
Chave de acesso gerada:
42.2604.99999999999999.55.001.000000001.1234567890
```

### 6. `certificado` - Verificar Certificado

Verifica a validade do certificado digital.

```bash
nfe \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  certificado
```

**Saída:**
```
Certificado válido!
Serial: 1234567890
Subject: CN=Transport Certificate
Validade: 2024-01-01 até 2025-01-01
```

### 7. `formatar` - Formatar Documentos

Formata CNPJ, CPF ou CEP.

```bash
# CNPJ
nfe formatar 12345678000195 --tipo cnpj

# CPF
nfe formatar 12345678909 --tipo cpf

# CEP
nfe formatar 01310100 --tipo cep

# Automático (detecta pelo tamanho)
nfe formatar 12345678000195
```

**Saída:**
```
Original: 12345678000195
Formatado: 12.345.678/0001-95
```

## Exemplos de Uso

### Script de Validação em Lote

```bash
#!/bin/bash

CHAVES=(
  "42150899999999550010000000011234567890"
  "42150899999999550010000000011234567891"
  "42150899999999550010000000011234567892"
)

for chave in "${CHAVES[@]}"; do
  echo "Consultando: $chave"
  nfe \
    --certificado ./cert.pem \
    --senha 123456 \
    --cnpj 99999999999999 \
    consultar "$chave"
  echo "---"
done
```

### Verificar Status Periodicamente

```bash
#!/bin/bash

while true; do
  echo "[$(date +%H:%M:%S)] Verificando status..."
  nfe \
    --certificado ./cert.pem \
    --senha 123456 \
    --cnpj 99999999999999 \
    status
  sleep 60
done
```

## Níveis de Log

```bash
nfe --log error consultar ...   # Apenas erros
nfe --log info consultar ...    # Padrão
nfe --log debug consultar ...   # Detalhado
nfe --log trace consultar ...   # Completo
```

## Códigos de Saída

| Código | Significado |
|--------|-------------|
| 0 | Sucesso |
| 1 | Erro (validação, certificado, rede, etc.) |

## Dicas

### Use aliases

```bash
# Adicione ao ~/.bashrc ou ~/.zshrc
alias nfse='nfe --certificado ./cert.pem --senha 123456 --cnpj 99999999999999'

# Uso:
nfse consultar 42150899999999550010000000011234567890
```

### Pipe output para arquivos

```bash
nfe consultar ... > resultado.txt 2>&1
```

### Script de monitoramento

```bash
#!/bin/bash

while true; do
  if ! nfe status 2>&1 | grep -q "Online"; then
    echo "ALERTA: SEFAZ offline!"
  fi
  sleep 300
done
```

## Troubleshooting

### "Certificado não encontrado"

```bash
ls -la ./cert.pem
nfe --certificado /home/user/certs/cert.pem ...
```

### "Senha incorreta"

```bash
nfe --senha "SenhaCorreta123" ...
```

### "CNPJ inválido"

```bash
nfe --cnpj 99999999999999 ...  # 14 dígitos
```

### "Chave de acesso inválida"

```bash
echo -n "42150899999999550010000000011234567890" | wc -c  # 44
```

---

**Próximos passos:**

- **[Exemplos](examples.md)** - Casos de uso completos
- **[FAQ](faq.md)** - Perguntas frequentes
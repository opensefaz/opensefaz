# CLI Reference

A interface de linha de comando (CLI) do OpenSefaz fornece acesso rápido às principais funcionalidades.

## Instalação

### Via Cargo (após publicação)

```bash
cargo install opensefaz-cli
```

### Build Manual

```bash
git clone https://github.com/opensefaz/opensefaz.git
cd opensefaz
cargo build --release -p opensefaz-cli

# O binário estará em:
./target/release/opensefaz
```

## Uso Geral

```bash
opensefaz [OPTIONS] <COMMAND>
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
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  consultar 42150899999999999999550010000000011234567890
```

**Saída:**
```
Consultando NF-e: 42150899999999999999550010000000011234567890
Status: Autorizado
Protocolo: Some("142230012345678")
Motivo: Autorizado o uso da NF-e
```

### 2. `status` - Status do Serviço

Verifica se o serviço da SEFAZ está online.

```bash
opensefaz \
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
opensefaz validar nfe.xml
```

**Saída:**
```
XML válido!
```

ou

```
XML inválido: XML não parece ser uma NF-e válida
```

### 4. `assinar` - Assinar XML

Assina um arquivo XML de NF-e com certificado digital.

```bash
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  assinar nfe.xml --saida nfe-assinada.xml
```

**Opções:**
- `arquivo`: XML original (obrigatório)
- `--saida, -s`: XML de saída (opcional, padrão: `<arquivo>_assinado.xml`)

**Saída:**
```
XML assinado com sucesso!
Salvo em: nfe-assinada.xml
```

### 5. `gerar-chave` - Gerar Chave de Acesso

Gera uma chave de acesso de teste.

```bash
opensefaz gerar-chave --estado 42 --cnpj 99999999999999
```

**Opções:**
- `--estado, -e`: Código do estado (2 dígitos, padrão: `42`)
- `--cnpj`: CNPJ do emitente (opcional, padrão: `99999999999999`)

**Saída:**
```
Chave de acesso gerada:
42.2604.99999999999999.55.001.000000001.1234567890
```

### 6. `certificado` - Verificar Certificado

Verifica a validade do certificado digital.

```bash
opensefaz \
  --certificado ./cert.pem \
  --senha 123456 \
  --cnpj 99999999999999 \
  certificado
```

**Saída:**
```
Certificado carregado com sucesso!
```

### 7. `formatar` - Formatar Documentos

Formata CNPJ, CPF ou CEP.

```bash
# CNPJ
opensefaz formatar 12345678000195 --tipo cnpj

# CPF
opensefaz formatar 12345678909 --tipo cpf

# CEP
opensefaz formatar 01310100 --tipo cep

# Automático (detecta pelo tamanho)
opensefaz formatar 12345678000195
```

**Opções:**
- `valor`: Valor a formatar (obrigatório)
- `--tipo, -t`: Tipo (cnpj/cpf/cep/auto, opcional)

**Saída:**
```
Original: 12345678000195
Formatado: 12.345.678/0001-95
```

## Exemplos de Uso

### Script de Validação em Lote

```bash
#!/bin/bash

# Validar múltiplas NF-es
CHAVES=(
  "42150899999999999999550010000000011234567890"
  "42150899999999999999550010000000011234567891"
  "42150899999999999999550010000000011234567892"
)

for chave in "${CHAVES[@]}"; do
  echo "Consultando: $chave"
  opensefaz \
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
  opensefaz \
    --certificado ./cert.pem \
    --senha 123456 \
    --cnpj 99999999999999 \
    status
  sleep 60
done
```

### Validar e Assinar XML

```bash
#!/bin/bash

XML="nfe.xml"

# Validar
echo "Validando XML..."
if opensefaz validar "$XML"; then
  # Assinar
  echo "Assinando XML..."
  opensefaz \
    --certificado ./cert.pem \
    --senha 123456 \
    --cnpj 99999999999999 \
    assinar "$XML" --saida "nfe-assinada.xml"
  
  echo "Processo concluído!"
else
  echo "XML inválido, não assinado."
  exit 1
fi
```

## Níveis de Log

A CLI suporta diferentes níveis de log para debug:

```bash
# Log mínimo (apenas erros)
opensefaz --log error consultar ...

# Log padrão (informações)
opensefaz --log info consultar ...

# Log detalhado (debug)
opensefaz --log debug consultar ...

# Log completo (trace)
opensefaz --log trace consultar ...
```

## Variáveis de Ambiente

Você pode usar variáveis de ambiente para evitar repetir opções:

```bash
export OPENSEFAZ_CERTIFICADO="./cert.pem"
export OPENSEFAZ_SENHA="123456"
export OPENSEFAZ_CNPJ="99999999999999"
export OPENSEFAZ_UF="SP"

# Agora pode usar sem repetir
opensefaz consultar 42150899999999999999550010000000011234567890
```

## Códigos de Saída

| Código | Significado |
|--------|-------------|
| 0 | Sucesso |
| 1 | Erro (validação, certificado, rede, etc.) |

## Dicas

### 1. Use aliases no shell

```bash
# Adicione ao ~/.bashrc ou ~/.zshrc
alias nfse='opensefaz --certificado ./cert.pem --senha 123456 --cnpj 99999999999999'

# Uso:
nfse consultar 42150899999999999999550010000000011234567890
```

### 2. Pipe output para arquivos

```bash
opensefaz consultar ... > resultado.txt 2>&1
```

### 3. Use jq para parsear JSON (futuro)

```bash
opensefaz consultar ... --json | jq '.status'
```

### 4. Script de monitoramento

```bash
#!/bin/bash

while true; do
  if ! opensefaz status 2>&1 | grep -q "Online"; then
    echo "ALERTA: SEFAZ offline!"
    # Enviar email, slack, etc.
  fi
  sleep 300
done
```

## Troubleshooting

### "Certificado não encontrado"

Verifique o caminho:
```bash
ls -la ./cert.pem
```

Use caminho absoluto se necessário:
```bash
opensefaz --certificado /home/user/certs/cert.pem ...
```

### "Senha incorreta"

A senha está correta? Lembre-se que é case-sensitive:
```bash
opensefaz --senha "SenhaCorreta123" ...
```

### "CNPJ inválido"

CNPJ deve ter 14 dígitos:
```bash
opensefaz --cnpj 99999999999999 ...  # 14 dígitos
```

### "Chave de acesso inválida"

Chave deve ter 44 dígitos:
```bash
echo -n "42150899999999999999550010000000011234567890" | wc -c  # 44
```

---

**Próximos passos:**

- **[Exemplos](examples.md)** - Casos de uso completos
- **[FAQ](faq.md)** - Perguntas frequentes

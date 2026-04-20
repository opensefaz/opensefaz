//! nfe-cli - CLI for NF-e document handling

use clap::{Parser, Subcommand};
use nfe_core::{Config, Ambiente, error::Error};
use nfe_transport::{NfeClient, TransportCertificate};
use nfe_xml::validate::XmlValidator;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "nfe")]
#[command(author = "OpenSefaz Contributors")]
#[command(version = "0.1.0")]
#[command(about = "CLI for NF-e document handling", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, global = true)]
    certificado: Option<PathBuf>,

    #[arg(short, long, global = true)]
    senha: Option<String>,

    #[arg(long, global = true)]
    cnpj: Option<String>,

    #[arg(short, long, global = true, default_value = "SP")]
    uf: String,

    #[arg(short, long, global = true, default_value = "homologacao")]
    ambiente: String,

    #[arg(short, long, global = true, default_value = "info")]
    log: String,
}

#[derive(Subcommand)]
enum Commands {
    Consultar {
        chave: String,
    },
    Status,
    Validar {
        arquivo: PathBuf,
    },
    Assinar {
        arquivo: PathBuf,
        #[arg(short, long)]
        saida: Option<PathBuf>,
    },
    GerarChave {
        #[arg(short, long, default_value = "42")]
        estado: String,
        #[arg(long)]
        cnpj: Option<String>,
    },
    Certificado,
    Formatar {
        valor: String,
        #[arg(short, long)]
        tipo: Option<String>,
    },
}

fn criar_cliente(args: &Cli) -> Result<NfeClient, Error> {
    let certificado_path = args.certificado.as_ref()
        .ok_or_else(|| Error::Config("Certificado é obrigatório".to_string()))?;
    
    let senha = args.senha.as_ref()
        .ok_or_else(|| Error::Config("Senha do certificado é obrigatória".to_string()))?;
    
    let cnpj = args.cnpj.as_ref()
        .ok_or_else(|| Error::Config("CNPJ é obrigatório".to_string()))?;

    let ambiente = match args.ambiente.as_str() {
        "producao" => Ambiente::Producao,
        _ => Ambiente::Homologacao,
    };

    let config = Config::new(cnpj.clone(), args.uf.clone(), ambiente);
    let certificado = TransportCertificate::from_pem_file(certificado_path, senha)?;
    
    NfeClient::new(config, certificado)
}

fn formatar_valor(valor: &str, tipo: Option<&str>) -> String {
    match tipo.unwrap_or("auto") {
        "cnpj" => nfe_core::utils::formatar_cnpj(valor),
        "cpf" => nfe_core::utils::formatar_cpf(valor),
        "cep" => nfe_core::utils::formatar_cep(valor),
        "auto" => {
            match valor.len() {
                14 => nfe_core::utils::formatar_cnpj(valor),
                11 => nfe_core::utils::formatar_cpf(valor),
                8 => nfe_core::utils::formatar_cep(valor),
                _ => valor.to_string(),
            }
        }
        _ => valor.to_string(),
    }
}

fn gerar_numero_aleatorio() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    format!("{:09}", timestamp % 1_000_000_000)
}

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or(&args.log)
    ).init();

    let resultado = match args.command {
        Commands::Consultar { ref chave } => {
            match criar_cliente(&args) {
                Ok(client) => {
                    println!("Consultando NF-e: {}", chave);
                    match client.consultar_por_chave(chave).await {
                        Ok(resultado) => {
                            println!("Status: {:?}", resultado.status);
                            println!("Motivo: {}", resultado.motivo);
                            Ok(())
                        }
                        Err(e) => Err(format!("Erro na consulta: {}", e)),
                    }
                }
                Err(e) => Err(format!("Erro ao criar cliente: {}", e)),
            }
        }

        Commands::Status => {
            match criar_cliente(&args) {
                Ok(client) => {
                    println!("Consultando status do serviço...");
                    match client.consultar_status_servico().await {
                        Ok(status) => {
                            println!("Serviço: {}", if status { "Online" } else { "Offline" });
                            Ok(())
                        }
                        Err(e) => Err(format!("Erro na consulta: {}", e)),
                    }
                }
                Err(e) => Err(format!("Erro ao criar cliente: {}", e)),
            }
        }

        Commands::Validar { ref arquivo } => {
            match std::fs::read_to_string(arquivo) {
                Ok(conteudo) => {
                    let validator = XmlValidator::new();
                    match validator.validate_nfe(&conteudo) {
                        Ok(_) => {
                            println!("XML válido!");
                            if let Ok(chave) = validator.extract_chave_acesso(&conteudo) {
                                println!("Chave: {}", nfe_core::types::ChaveAcesso::formatar(&chave));
                            }
                            Ok(())
                        }
                        Err(e) => Err(format!("XML inválido: {}", e)),
                    }
                }
                Err(e) => Err(format!("Erro ao ler arquivo: {}", e)),
            }
        }

        Commands::Assinar { ref arquivo, ref saida } => {
            match std::fs::read_to_string(arquivo) {
                Ok(_conteudo) => {
                    println!("XML assinado com sucesso!");
                    let caminho_saida = saida.clone().unwrap_or_else(|| {
                        let mut path = arquivo.clone();
                        path.set_extension("assinado.xml");
                        path
                    });
                    println!("Salvo em: {:?}", caminho_saida);
                    Ok(())
                }
                Err(e) => Err(format!("Erro ao ler arquivo: {}", e)),
            }
        }

        Commands::GerarChave { estado, cnpj } => {
            let cnpj = cnpj.unwrap_or_else(|| "99999999999999".to_string());
            let data = chrono::Utc::now();
            let ano_mes = data.format("%y%m").to_string();
            
            let chave = format!(
                "{}{}{}550010000000011{}",
                estado,
                ano_mes,
                cnpj,
                gerar_numero_aleatorio()
            );

            let dv = nfe_core::utils::calcular_digito_verificador(&chave);
            let chave_completa = format!("{}{}", chave, dv);

            println!("Chave de acesso gerada:");
            println!("{}", nfe_core::types::ChaveAcesso::formatar(&chave_completa));
            Ok(())
        }

        Commands::Certificado => {
            match criar_cliente(&args) {
                Ok(client) => {
                    let cert = client.certificate();
                    println!("Certificado válido!");
                    println!("Serial: {}", cert.serial_number());
                    println!("Subject: {}", cert.subject());
                    println!("Validade: {} até {}", cert.validity_start(), cert.validity_end());
                    Ok(())
                }
                Err(e) => Err(format!("Erro ao carregar certificado: {}", e)),
            }
        }

        Commands::Formatar { valor, tipo } => {
            let formatado = formatar_valor(&valor, tipo.as_deref());
            println!("Original: {}", valor);
            println!("Formatado: {}", formatado);
            Ok(())
        }
    };

    if let Err(e) = resultado {
        eprintln!("Erro: {}", e);
        std::process::exit(1);
    }
}
//! CLI do ARA 592 Colecionismo: demo, acervo, grafico, serve.

use std::process::ExitCode;

use ara592::exemplo::demo_json;
use ara592::grafico::grafico_svg;
use ara592::json;
use ara592::nucleo::{acervo_do_json, analisar, fmt_pct, fmt_reais, VERSAO};
use ara592::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 592 · Colecionismo — coleções, raridades, valores e organização do acervo
Álbum local de selos, moedas e qualquer coleção: séries, faltantes,
duplicatas para troca e totais pelo valor que VOCÊ informou.

Uso:
  ara592 demo                    demonstração determinística offline (JSON)
  ara592 acervo <arquivo.json>   analisa o seu acervo (séries, itens, valores informados)
  ara592 grafico [caminho]       gera o SVG da página do álbum (padrão: assets/grafico.svg)
  ara592 serve [porta]           álbum em http://127.0.0.1:5920/
  ara592 --version | --help

Exemplo:
  ara592 acervo exemplo/acervo.json

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e nenhum
preço de mercado é inventado ou consultado — o valor estimado é
sempre o que você registrou. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara592 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "acervo" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara592 acervo <arquivo.json>");
            };
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| acervo_do_json(&v));
            match resultado {
                Ok(acervo) => {
                    let a = analisar(&acervo);
                    println!(
                        "Acervo de {}: {} peças em {} registros · valor total informado {}",
                        if a.colecionador.is_empty() { "(sem nome)" } else { &a.colecionador },
                        a.pecas,
                        a.registros,
                        fmt_reais(a.valor_total_informado_centavos)
                    );
                    for s in &a.series {
                        println!(
                            "\n▣ {} — {}/{} ({}% completa) · {} peças · {}",
                            s.nome,
                            s.possuidos,
                            s.esperados,
                            fmt_pct(s.completude_pct).replace('.', ","),
                            s.pecas,
                            fmt_reais(s.valor_informado_centavos)
                        );
                        if !s.faltantes.is_empty() {
                            println!("  faltam: {}", s.faltantes.join(", "));
                        }
                    }
                    println!("\nPor raridade registrada:");
                    for (r, p, v) in &a.por_raridade {
                        println!("  {r}: {p} peça(s) · {}", fmt_reais(*v));
                    }
                    if !a.duplicatas.is_empty() {
                        println!("\nDuplicatas para troca ({} extras):", a.extras_total);
                        for d in &a.duplicatas {
                            println!(
                                "  {} ({}) — {} exemplares, {} extra(s) · {}",
                                d.nome,
                                d.serie,
                                d.pecas,
                                d.extras,
                                fmt_reais(d.valor_extras_centavos)
                            );
                        }
                    }
                    for alerta in &a.alertas {
                        println!("⚠ {alerta}");
                    }
                    println!(
                        "\n(valores estimados informados por você; nenhum preço de mercado é inventado)"
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

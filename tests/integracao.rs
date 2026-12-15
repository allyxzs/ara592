//! Testes de integração do ARA 592: núcleo, demo/grafico determinísticos
//! e servidor HTTP local (health/demo/POST/página).

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use ara592::exemplo::{acervo_demo, demo_json};
use ara592::grafico::grafico_svg;
use ara592::json;
use ara592::nucleo::{acervo_do_json, analisar};
use ara592::web::{servir, PAGINA, PORTA_PADRAO};

#[test]
fn demo_e_deterministica_e_coerente() {
    assert_eq!(demo_json(), demo_json());
    let a = analisar(&acervo_demo());
    assert_eq!(a.registros, 12);
    assert_eq!(a.pecas, 20);
    assert_eq!(a.itens_sem_valor, 1);
    // clássicos: 4 de 6 possuídos, faltam 90 réis e inclinado 30
    let classicos = &a.series[0];
    assert_eq!(classicos.possuidos, 4);
    assert_eq!(classicos.faltantes.len(), 2);
    assert!(classicos.faltantes.iter().any(|f| f.contains("90 réis")));
    // moedas: faltam 50 centavos e 1 real 1994
    assert_eq!(a.series[1].faltantes.len(), 2);
    // comemorativos: falta só o Ano Internacional da Criança
    assert_eq!(a.series[2].faltantes.len(), 1);
    // extras: inclinado 1 + 1cent 3 + 5cent 1 + 1real98 2 + sesqui 1 = 8
    assert_eq!(a.extras_total, 8);
    assert_eq!(a.mais_valiosos[0].nome, "Olho de boi 30 réis");
}

#[test]
fn grafico_deterministico_com_series() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("Selos clássicos do Brasil"));
    assert!(svg.contains("nenhum preço de mercado é inventado"));
    assert!(svg.starts_with("<svg"));
}

#[test]
fn acervo_do_json_valida_entrada() {
    let ok = json::analisar(
        r#"{"colecionador":"Eu","series":[{"nome":"S","esperados":["A","B"]}],
            "itens":[{"nome":"A","serie":"S","ano":2000,"conservacao":"boa",
                      "raridade":"rara","valor_estimado_centavos":12345,"quantidade":2}]}"#,
    )
    .unwrap();
    let acervo = acervo_do_json(&ok).unwrap();
    let a = analisar(&acervo);
    assert_eq!(a.valor_total_informado_centavos, 24690);
    assert_eq!(a.series[0].faltantes, vec!["B".to_string()]);

    let sem_itens = json::analisar(r#"{"colecionador":"Eu"}"#).unwrap();
    assert!(acervo_do_json(&sem_itens).is_err());
    let qtd_zero = json::analisar(
        r#"{"itens":[{"nome":"A","quantidade":0}]}"#,
    )
    .unwrap();
    assert!(acervo_do_json(&qtd_zero).is_err());
    let valor_negativo = json::analisar(
        r#"{"itens":[{"nome":"A","valor_estimado_centavos":-5}]}"#,
    )
    .unwrap();
    assert!(acervo_do_json(&valor_negativo).is_err());
}

#[test]
fn pagina_e_um_album_com_lupa() {
    assert!(PAGINA.contains("ARA 592"));
    assert!(PAGINA.contains("lupa"));
    assert!(PAGINA.contains("bolso"));
    assert!(PAGINA.contains("picote"));
    assert_eq!(PORTA_PADRAO, 5920);
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 15920;
    std::thread::spawn(move || {
        let _ = servir(porta);
    });
    // espera o servidor subir
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains(r#"{"ok":true,"agente":"ara592","porta":5920}"#), "{health}");

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"agente\":\"ara592\""));
    assert!(demo.contains("Olho de boi 30 réis"));

    let corpo = r#"{"colecionador":"Teste","series":[{"nome":"S","esperados":["A","B"]}],"itens":[{"nome":"A","serie":"S","valor_estimado_centavos":1000,"quantidade":3}]}"#;
    let post = requisicao(
        porta,
        &format!(
            "POST /api/acervo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("\"faltantes\":[\"B\"]"), "{post}");
    assert!(post.contains("\"extras_total\":2"), "{post}");

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("álbum de selos e moedas"));

    let nao_existe = requisicao(porta, "GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(nao_existe.contains("404"));
}

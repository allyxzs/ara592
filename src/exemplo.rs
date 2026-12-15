//! Demo determinística offline: acervo fictício fixo de selos e moedas.
//! Todos os valores são fictícios e "informados" pelo colecionador
//! fictício — nenhum preço de mercado real é afirmado.

use crate::json::escapar;
use crate::nucleo::{analisar, Acervo, Item, SerieEsperada, REFERENCIA_DEMO};

fn item(
    nome: &str,
    serie: &str,
    ano: Option<i64>,
    conservacao: &str,
    raridade: &str,
    valor: Option<i64>,
    quantidade: i64,
) -> Item {
    Item {
        nome: nome.into(),
        serie: serie.into(),
        ano,
        conservacao: conservacao.into(),
        raridade: raridade.into(),
        valor_estimado_centavos: valor,
        quantidade,
    }
}

pub fn acervo_demo() -> Acervo {
    Acervo {
        colecionador: "Colecionadora fictícia (demo)".into(),
        series: vec![
            SerieEsperada {
                nome: "Selos clássicos do Brasil".into(),
                esperados: vec![
                    "Olho de boi 30 réis".into(),
                    "Olho de boi 60 réis".into(),
                    "Olho de boi 90 réis".into(),
                    "Inclinado 10 réis".into(),
                    "Inclinado 30 réis".into(),
                    "Vertical 10 réis".into(),
                ],
            },
            SerieEsperada {
                nome: "Moedas do Plano Real".into(),
                esperados: vec![
                    "1 centavo 1994".into(),
                    "5 centavos 1994".into(),
                    "10 centavos 1994".into(),
                    "25 centavos 1994".into(),
                    "50 centavos 1994".into(),
                    "1 real 1994".into(),
                    "1 real 1998 (bimetálica)".into(),
                ],
            },
            SerieEsperada {
                nome: "Selos comemorativos".into(),
                esperados: vec![
                    "Copa do Mundo 1970".into(),
                    "Sesquicentenário 1972".into(),
                    "Centenário do telefone 1976".into(),
                    "Ano Internacional da Criança 1979".into(),
                ],
            },
        ],
        itens: vec![
            item("Olho de boi 30 réis", "Selos clássicos do Brasil", Some(1843), "boa", "muito rara", Some(850_000), 1),
            item("Olho de boi 60 réis", "Selos clássicos do Brasil", Some(1843), "regular", "muito rara", Some(620_000), 1),
            item("Inclinado 10 réis", "Selos clássicos do Brasil", Some(1844), "boa", "rara", Some(140_000), 2),
            item("Vertical 10 réis", "Selos clássicos do Brasil", Some(1845), "ruim", "rara", None, 1),
            item("1 centavo 1994", "Moedas do Plano Real", Some(1994), "excelente", "comum", Some(300), 4),
            item("5 centavos 1994", "Moedas do Plano Real", Some(1994), "excelente", "comum", Some(250), 2),
            item("10 centavos 1994", "Moedas do Plano Real", Some(1994), "boa", "comum", Some(200), 1),
            item("25 centavos 1994", "Moedas do Plano Real", Some(1994), "boa", "incomum", Some(450), 1),
            item("1 real 1998 (bimetálica)", "Moedas do Plano Real", Some(1998), "excelente", "incomum", Some(1_800), 3),
            item("Copa do Mundo 1970", "Selos comemorativos", Some(1970), "excelente", "incomum", Some(9_500), 1),
            item("Sesquicentenário 1972", "Selos comemorativos", Some(1972), "boa", "comum", Some(2_200), 2),
            item("Centenário do telefone 1976", "Selos comemorativos", Some(1976), "excelente", "comum", Some(1_500), 1),
        ],
    }
}

pub fn demo_json() -> String {
    let acervo = acervo_demo();
    let analise = analisar(&acervo);
    let itens: Vec<String> = acervo.itens.iter().map(|i| i.json()).collect();
    format!(
        "{{\"agente\":\"ara592\",\"referencia\":{},\"demo\":true,\"itens\":[{}],\"analise\":{}}}",
        escapar(REFERENCIA_DEMO),
        itens.join(","),
        analise.json()
    )
}

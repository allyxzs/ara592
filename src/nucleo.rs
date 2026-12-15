//! Núcleo do ARA 592 Colecionismo: acervo, séries, faltantes, duplicatas.
//!
//! Regra de ouro: o valor estimado é SEMPRE o informado pelo usuário
//! (`valor_estimado_centavos`). Este código nunca inventa preço de
//! mercado, nunca consulta catálogo externo e nunca "avalia" uma peça:
//! item sem valor informado entra como "sem valor informado" e fica
//! fora da soma, com alerta explícito.

use std::collections::BTreeMap;

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
pub const REFERENCIA_DEMO: &str = "2026-12-15";

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub nome: String,
    pub serie: String,
    pub ano: Option<i64>,
    pub conservacao: String,
    pub raridade: String,
    /// Valor estimado INFORMADO pelo usuário, em centavos. `None` =
    /// não informado (nunca estimado por nós).
    pub valor_estimado_centavos: Option<i64>,
    pub quantidade: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SerieEsperada {
    pub nome: String,
    /// Universo esperado da série: nomes das peças que a completam.
    pub esperados: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Acervo {
    pub colecionador: String,
    pub series: Vec<SerieEsperada>,
    pub itens: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumoSerie {
    pub nome: String,
    pub registros: usize,
    pub pecas: i64,
    pub valor_informado_centavos: i64,
    pub sem_valor: usize,
    pub esperados: usize,
    pub possuidos: usize,
    pub faltantes: Vec<String>,
    pub completude_pct: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Duplicata {
    pub nome: String,
    pub serie: String,
    pub pecas: i64,
    pub extras: i64,
    pub valor_extras_centavos: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub colecionador: String,
    pub registros: usize,
    pub pecas: i64,
    pub valor_total_informado_centavos: i64,
    pub itens_sem_valor: usize,
    pub series: Vec<ResumoSerie>,
    pub por_raridade: Vec<(String, i64, i64)>, // (raridade, peças, valor informado)
    pub por_conservacao: Vec<(String, i64)>,
    pub duplicatas: Vec<Duplicata>,
    pub extras_total: i64,
    pub mais_valiosos: Vec<Item>,
    pub alertas: Vec<String>,
}

/// Normaliza para comparar nomes (minúsculas, sem espaços nas pontas).
pub fn chave(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Ordem canônica de raridade registrada (da mais comum à mais rara).
pub fn ordem_raridade(r: &str) -> usize {
    match chave(r).as_str() {
        "comum" => 0,
        "incomum" => 1,
        "rara" | "raro" => 2,
        "muito rara" | "muito raro" => 3,
        "raríssima" | "rarissima" | "raríssimo" | "rarissimo" => 4,
        _ => 5,
    }
}

pub fn fmt_pct(v: f64) -> String {
    format!("{:.1}", v)
}

/// Formata centavos como R$ 1.234,56 (determinístico, sem locale).
pub fn fmt_reais(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    let abs = centavos.unsigned_abs();
    let inteiro = abs / 100;
    let resto = abs % 100;
    let digitos = inteiro.to_string();
    let mut agrupado = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    format!("{sinal}R$ {agrupado},{resto:02}")
}

fn texto_de(v: &Valor, campo: &str) -> String {
    v.get(campo)
        .and_then(|x| x.texto())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn inteiro_de(v: &Valor, campo: &str) -> Option<i64> {
    match v.get(campo) {
        Some(Valor::Numero(n)) => Some(*n as i64),
        _ => None,
    }
}

/// Lê o acervo do JSON do usuário:
/// `{colecionador, series:[{nome, esperados:[...]}],
///   itens:[{nome, serie, ano, conservacao, raridade,
///           valor_estimado_centavos, quantidade}]}`.
pub fn acervo_do_json(v: &Valor) -> Result<Acervo, String> {
    let mut acervo = Acervo {
        colecionador: texto_de(v, "colecionador"),
        ..Default::default()
    };
    if let Some(series) = v.get("series").and_then(|s| s.lista()) {
        for s in series {
            let nome = texto_de(s, "nome");
            if nome.is_empty() {
                return Err("série sem nome".into());
            }
            let esperados = s
                .get("esperados")
                .map(|e| e.textos())
                .unwrap_or_default();
            acervo.series.push(SerieEsperada { nome, esperados });
        }
    }
    let itens = v
        .get("itens")
        .and_then(|i| i.lista())
        .ok_or("informe \"itens\": [...]")?;
    for (idx, it) in itens.iter().enumerate() {
        let nome = texto_de(it, "nome");
        if nome.is_empty() {
            return Err(format!("item {} sem nome", idx + 1));
        }
        let quantidade = inteiro_de(it, "quantidade").unwrap_or(1);
        if quantidade < 1 {
            return Err(format!("item \"{nome}\": quantidade precisa ser >= 1"));
        }
        let valor = inteiro_de(it, "valor_estimado_centavos");
        if let Some(c) = valor {
            if c < 0 {
                return Err(format!("item \"{nome}\": valor estimado negativo"));
            }
        }
        acervo.itens.push(Item {
            nome,
            serie: {
                let s = texto_de(it, "serie");
                if s.is_empty() { "Sem série".into() } else { s }
            },
            ano: inteiro_de(it, "ano"),
            conservacao: {
                let s = texto_de(it, "conservacao");
                if s.is_empty() { "não registrada".into() } else { s }
            },
            raridade: {
                let s = texto_de(it, "raridade");
                if s.is_empty() { "não registrada".into() } else { s }
            },
            valor_estimado_centavos: valor,
            quantidade,
        });
    }
    Ok(acervo)
}

pub fn analisar(acervo: &Acervo) -> Analise {
    let pecas: i64 = acervo.itens.iter().map(|i| i.quantidade).sum();
    let valor_total: i64 = acervo
        .itens
        .iter()
        .filter_map(|i| i.valor_estimado_centavos.map(|c| c * i.quantidade))
        .sum();
    let sem_valor = acervo
        .itens
        .iter()
        .filter(|i| i.valor_estimado_centavos.is_none())
        .count();

    // --- séries: universo esperado × possuídos = faltantes ---
    let mut nomes_series: Vec<String> = Vec::new();
    for s in &acervo.series {
        if !nomes_series.iter().any(|n| chave(n) == chave(&s.nome)) {
            nomes_series.push(s.nome.clone());
        }
    }
    for i in &acervo.itens {
        if !nomes_series.iter().any(|n| chave(n) == chave(&i.serie)) {
            nomes_series.push(i.serie.clone());
        }
    }
    let mut series = Vec::new();
    for nome in &nomes_series {
        let da_serie: Vec<&Item> = acervo
            .itens
            .iter()
            .filter(|i| chave(&i.serie) == chave(nome))
            .collect();
        let esperados: Vec<String> = acervo
            .series
            .iter()
            .find(|s| chave(&s.nome) == chave(nome))
            .map(|s| s.esperados.clone())
            .unwrap_or_default();
        let possuidos_chaves: Vec<String> =
            da_serie.iter().map(|i| chave(&i.nome)).collect();
        let faltantes: Vec<String> = esperados
            .iter()
            .filter(|e| !possuidos_chaves.contains(&chave(e)))
            .cloned()
            .collect();
        let possuidos = esperados.len() - faltantes.len();
        let completude = if esperados.is_empty() {
            100.0
        } else {
            100.0 * possuidos as f64 / esperados.len() as f64
        };
        series.push(ResumoSerie {
            nome: nome.clone(),
            registros: da_serie.len(),
            pecas: da_serie.iter().map(|i| i.quantidade).sum(),
            valor_informado_centavos: da_serie
                .iter()
                .filter_map(|i| i.valor_estimado_centavos.map(|c| c * i.quantidade))
                .sum(),
            sem_valor: da_serie
                .iter()
                .filter(|i| i.valor_estimado_centavos.is_none())
                .count(),
            esperados: esperados.len(),
            possuidos,
            faltantes,
            completude_pct: completude,
        });
    }

    // --- totais por raridade registrada e por conservação ---
    let mut rar: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut cons: BTreeMap<String, i64> = BTreeMap::new();
    for i in &acervo.itens {
        let e = rar.entry(i.raridade.clone()).or_default();
        e.0 += i.quantidade;
        e.1 += i.valor_estimado_centavos.unwrap_or(0) * i.quantidade;
        *cons.entry(i.conservacao.clone()).or_default() += i.quantidade;
    }
    let mut por_raridade: Vec<(String, i64, i64)> =
        rar.into_iter().map(|(k, (p, v))| (k, p, v)).collect();
    por_raridade.sort_by(|a, b| {
        ordem_raridade(&a.0)
            .cmp(&ordem_raridade(&b.0))
            .then(a.0.cmp(&b.0))
    });
    let por_conservacao: Vec<(String, i64)> = cons.into_iter().collect();

    // --- duplicatas: mesma peça (nome+série) com mais de 1 exemplar ---
    let mut grupos: BTreeMap<(String, String), (String, String, i64, i64)> = BTreeMap::new();
    for i in &acervo.itens {
        let e = grupos
            .entry((chave(&i.nome), chave(&i.serie)))
            .or_insert_with(|| (i.nome.clone(), i.serie.clone(), 0, 0));
        e.2 += i.quantidade;
        e.3 += i.valor_estimado_centavos.unwrap_or(0) * i.quantidade;
    }
    let mut duplicatas: Vec<Duplicata> = grupos
        .into_values()
        .filter(|(_, _, q, _)| *q > 1)
        .map(|(nome, serie, q, valor)| Duplicata {
            nome,
            serie,
            pecas: q,
            extras: q - 1,
            // valor dos extras = proporcional ao informado (nunca inventado)
            valor_extras_centavos: if q > 0 { valor * (q - 1) / q } else { 0 },
        })
        .collect();
    duplicatas.sort_by(|a, b| b.extras.cmp(&a.extras).then(a.nome.cmp(&b.nome)));
    let extras_total: i64 = duplicatas.iter().map(|d| d.extras).sum();

    // --- mais valiosos SEGUNDO O VALOR INFORMADO ---
    let mut com_valor: Vec<Item> = acervo
        .itens
        .iter()
        .filter(|i| i.valor_estimado_centavos.is_some())
        .cloned()
        .collect();
    com_valor.sort_by(|a, b| {
        b.valor_estimado_centavos
            .cmp(&a.valor_estimado_centavos)
            .then(a.nome.cmp(&b.nome))
    });
    com_valor.truncate(5);

    // --- alertas honestos de organização ---
    let mut alertas = Vec::new();
    if sem_valor > 0 {
        alertas.push(format!(
            "{sem_valor} registro(s) sem valor informado — fora da soma (não estimamos preço)"
        ));
    }
    for i in &acervo.itens {
        if matches!(chave(&i.conservacao).as_str(), "ruim" | "danificada" | "danificado") {
            alertas.push(format!(
                "\"{}\" ({}) com conservação {} — considere restaurar/proteger",
                i.nome, i.serie, i.conservacao
            ));
        }
        if i.ano.is_none() {
            alertas.push(format!("\"{}\" ({}) sem ano registrado", i.nome, i.serie));
        }
    }
    for s in &series {
        if s.esperados == 0 && s.registros > 0 {
            alertas.push(format!(
                "série \"{}\" sem universo esperado definido — faltantes não calculáveis",
                s.nome
            ));
        }
    }

    Analise {
        colecionador: acervo.colecionador.clone(),
        registros: acervo.itens.len(),
        pecas,
        valor_total_informado_centavos: valor_total,
        itens_sem_valor: sem_valor,
        series,
        por_raridade,
        por_conservacao,
        duplicatas,
        extras_total,
        mais_valiosos: com_valor,
        alertas,
    }
}

impl Item {
    pub fn json(&self) -> String {
        format!(
            "{{\"nome\":{},\"serie\":{},\"ano\":{},\"conservacao\":{},\"raridade\":{},\
             \"valor_estimado_centavos\":{},\"quantidade\":{}}}",
            escapar(&self.nome),
            escapar(&self.serie),
            self.ano.map(|a| a.to_string()).unwrap_or_else(|| "null".into()),
            escapar(&self.conservacao),
            escapar(&self.raridade),
            self.valor_estimado_centavos
                .map(|c| c.to_string())
                .unwrap_or_else(|| "null".into()),
            self.quantidade
        )
    }
}

impl Analise {
    pub fn json(&self) -> String {
        let series: Vec<String> = self
            .series
            .iter()
            .map(|s| {
                format!(
                    "{{\"nome\":{},\"registros\":{},\"pecas\":{},\
                     \"valor_informado_centavos\":{},\"sem_valor\":{},\"esperados\":{},\
                     \"possuidos\":{},\"faltantes\":{},\"completude_pct\":{}}}",
                    escapar(&s.nome),
                    s.registros,
                    s.pecas,
                    s.valor_informado_centavos,
                    s.sem_valor,
                    s.esperados,
                    s.possuidos,
                    lista_textos(&s.faltantes),
                    fmt_pct(s.completude_pct)
                )
            })
            .collect();
        let raridade: Vec<String> = self
            .por_raridade
            .iter()
            .map(|(r, p, v)| {
                format!(
                    "{{\"raridade\":{},\"pecas\":{},\"valor_informado_centavos\":{}}}",
                    escapar(r),
                    p,
                    v
                )
            })
            .collect();
        let conservacao: Vec<String> = self
            .por_conservacao
            .iter()
            .map(|(c, p)| format!("{{\"conservacao\":{},\"pecas\":{}}}", escapar(c), p))
            .collect();
        let duplicatas: Vec<String> = self
            .duplicatas
            .iter()
            .map(|d| {
                format!(
                    "{{\"nome\":{},\"serie\":{},\"pecas\":{},\"extras\":{},\
                     \"valor_extras_centavos\":{}}}",
                    escapar(&d.nome),
                    escapar(&d.serie),
                    d.pecas,
                    d.extras,
                    d.valor_extras_centavos
                )
            })
            .collect();
        format!(
            "{{\"colecionador\":{},\"registros\":{},\"pecas\":{},\
             \"valor_total_informado_centavos\":{},\"itens_sem_valor\":{},\
             \"series\":[{}],\"por_raridade\":[{}],\"por_conservacao\":[{}],\
             \"duplicatas\":[{}],\"extras_total\":{},\"mais_valiosos\":[{}],\
             \"alertas\":{},\"nota_valores\":{}}}",
            escapar(&self.colecionador),
            self.registros,
            self.pecas,
            self.valor_total_informado_centavos,
            self.itens_sem_valor,
            series.join(","),
            raridade.join(","),
            conservacao.join(","),
            duplicatas.join(","),
            self.extras_total,
            self.mais_valiosos
                .iter()
                .map(|i| i.json())
                .collect::<Vec<_>>()
                .join(","),
            lista_textos(&self.alertas),
            escapar("valores estimados informados pelo usuário; nenhum preço de mercado é inventado ou consultado")
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item(nome: &str, serie: &str, valor: Option<i64>, qtd: i64) -> Item {
        Item {
            nome: nome.into(),
            serie: serie.into(),
            ano: Some(1900),
            conservacao: "boa".into(),
            raridade: "comum".into(),
            valor_estimado_centavos: valor,
            quantidade: qtd,
        }
    }

    #[test]
    fn faltantes_sao_esperados_menos_possuidos() {
        let acervo = Acervo {
            colecionador: "Teste".into(),
            series: vec![SerieEsperada {
                nome: "Selos".into(),
                esperados: vec!["A".into(), "B".into(), "C".into()],
            }],
            itens: vec![item("a", "Selos", Some(100), 1)],
        };
        let a = analisar(&acervo);
        assert_eq!(a.series[0].faltantes, vec!["B".to_string(), "C".to_string()]);
        assert_eq!(a.series[0].possuidos, 1);
        assert!((a.series[0].completude_pct - 33.3).abs() < 0.1);
    }

    #[test]
    fn sem_valor_informado_fica_fora_da_soma() {
        let acervo = Acervo {
            itens: vec![
                item("X", "S", Some(500), 2),
                item("Y", "S", None, 3),
            ],
            ..Default::default()
        };
        let a = analisar(&acervo);
        assert_eq!(a.valor_total_informado_centavos, 1000);
        assert_eq!(a.itens_sem_valor, 1);
        assert_eq!(a.pecas, 5);
        assert!(a.alertas.iter().any(|t| t.contains("sem valor informado")));
    }

    #[test]
    fn duplicatas_contam_extras() {
        let acervo = Acervo {
            itens: vec![item("Moeda", "M", Some(200), 3), item("Outra", "M", Some(1), 1)],
            ..Default::default()
        };
        let a = analisar(&acervo);
        assert_eq!(a.duplicatas.len(), 1);
        assert_eq!(a.duplicatas[0].extras, 2);
        assert_eq!(a.duplicatas[0].valor_extras_centavos, 400);
        assert_eq!(a.extras_total, 2);
    }

    #[test]
    fn reais_formatados() {
        assert_eq!(fmt_reais(123456), "R$ 1.234,56");
        assert_eq!(fmt_reais(5), "R$ 0,05");
        assert_eq!(fmt_reais(100000000), "R$ 1.000.000,00");
    }
}

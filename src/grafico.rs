//! Gráfico SVG determinístico gerado pelo próprio código: uma página de
//! álbum com, por série, a completude (possuidos/esperados) e o valor
//! total INFORMADO pelo usuário. Byte a byte igual a cada geração.

use crate::exemplo::acervo_demo;
use crate::nucleo::{analisar, fmt_pct, fmt_reais};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let analise = analisar(&acervo_demo());
    let largura = 860;
    let altura = 150 + analise.series.len() * 96 + 70;
    let max_valor = analise
        .series
        .iter()
        .map(|s| s.valor_informado_centavos)
        .max()
        .unwrap_or(1)
        .max(1);
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" \
         viewBox=\"0 0 {largura} {altura}\" font-family=\"Georgia, serif\">\n"
    ));
    // página de álbum: papel creme, lombada à esquerda, furos de argola
    svg.push_str(&format!(
        "<rect width=\"{largura}\" height=\"{altura}\" fill=\"#f3ead2\"/>\n\
         <rect x=\"0\" width=\"46\" height=\"{altura}\" fill=\"#5b3a2a\"/>\n"
    ));
    for i in 0..4 {
        let y = 70 + i * ((altura - 140) / 3.max(1));
        svg.push_str(&format!(
            "<circle cx=\"23\" cy=\"{y}\" r=\"9\" fill=\"#f3ead2\" stroke=\"#3d2718\" stroke-width=\"3\"/>\n"
        ));
    }
    svg.push_str(
        "<text x=\"70\" y=\"52\" font-size=\"27\" font-weight=\"bold\" fill=\"#3d2718\">\
         ARA 592 · Colecionismo — página do álbum</text>\n\
         <text x=\"70\" y=\"80\" font-size=\"15\" font-style=\"italic\" fill=\"#6b5138\">\
         completude por série e valor total informado pelo colecionador (demo fictícia)</text>\n",
    );
    let mut y = 118usize;
    for s in &analise.series {
        let barra_comp = (560.0 * s.completude_pct / 100.0) as i64;
        let barra_valor = (560.0 * s.valor_informado_centavos as f64 / max_valor as f64) as i64;
        // bolso transparente da página
        svg.push_str(&format!(
            "<rect x=\"70\" y=\"{y}\" width=\"730\" height=\"82\" fill=\"#ffffff\" fill-opacity=\"0.45\" \
             stroke=\"#b9a888\" stroke-dasharray=\"5 4\"/>\n\
             <text x=\"86\" y=\"{}\" font-size=\"18\" font-weight=\"bold\" fill=\"#3d2718\">{}</text>\n\
             <text x=\"784\" y=\"{}\" font-size=\"15\" text-anchor=\"end\" fill=\"#6b5138\">\
             {}/{} peças · faltam {}</text>\n",
            y + 26,
            esc(&s.nome),
            y + 26,
            s.possuidos,
            s.esperados,
            s.faltantes.len()
        ));
        // completude (verde-álbum) com picote de selo
        svg.push_str(&format!(
            "<rect x=\"86\" y=\"{}\" width=\"560\" height=\"15\" fill=\"#e4d9bd\"/>\n\
             <rect x=\"86\" y=\"{}\" width=\"{barra_comp}\" height=\"15\" fill=\"#2e6f5e\"/>\n\
             <text x=\"656\" y=\"{}\" font-size=\"14\" fill=\"#2e6f5e\">{}% completa</text>\n",
            y + 36,
            y + 36,
            y + 49,
            fmt_pct(s.completude_pct).replace('.', ",")
        ));
        // valor informado (dourado de moeda)
        svg.push_str(&format!(
            "<rect x=\"86\" y=\"{}\" width=\"560\" height=\"15\" fill=\"#e4d9bd\"/>\n\
             <rect x=\"86\" y=\"{}\" width=\"{barra_valor}\" height=\"15\" fill=\"#b8862b\"/>\n\
             <text x=\"656\" y=\"{}\" font-size=\"14\" fill=\"#8a5f14\">{}</text>\n",
            y + 58,
            y + 58,
            y + 71,
            esc(&fmt_reais(s.valor_informado_centavos))
        ));
        y += 96;
    }
    svg.push_str(&format!(
        "<text x=\"70\" y=\"{}\" font-size=\"14\" font-style=\"italic\" fill=\"#6b5138\">\
         valores estimados informados pelo usuário — nenhum preço de mercado é inventado ou consultado · \
         {} peças · {} extras duplicados</text>\n</svg>\n",
        y + 26,
        analise.pecas,
        analise.extras_total
    ));
    svg
}

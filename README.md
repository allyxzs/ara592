# ARA 592 · Colecionismo

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="140" alt="Logo do ARA 592: selo com picotes, moeda e lupa sobre página de álbum">

> **Coleções, raridades, valores e organização do acervo** — um álbum de
> selos e moedas aberto sobre a sua mesa, com bolsos transparentes,
> picotes, lombada com argolas e uma lupa para olhar cada peça de perto.
> 100% local, em Rust, sem nenhuma crate externa.

Família **ARA 5xx** (agentes de domínio). Descrição oficial:
*"ARA 592 · Colecionismo — coleções, raridades, valores e organização do acervo (família ARA 5xx)"*.

## O que ele faz

Você registra o seu acervo num arquivo JSON (ou pela página do álbum) e
o ARA 592 organiza:

- **Itens do acervo** — nome, série, ano, conservação, raridade
  registrada, quantidade e **valor estimado informado por você**
  (`valor_estimado_centavos`).
- **Faltantes de cada série** — você define o universo esperado
  (`series[].esperados`) e ele cruza com o que você possui: o que
  falta, quantas peças já tem e a **completude %** da série.
- **Totais** por série, por raridade registrada e por conservação,
  sempre somando apenas os valores que você informou.
- **Duplicatas para troca** — peças com mais de um exemplar, com o
  número de extras e o valor dos extras (proporcional ao informado).
- **Alertas honestos** — item sem valor informado, conservação ruim,
  ano não registrado, série sem universo esperado definido.
- **Gráfico SVG determinístico** gerado pelo próprio código
  (`assets/grafico.svg`), conferido byte a byte no `make check`.

### ⚠ Sobre valores — a regra de ouro

O valor estimado é **sempre o informado pelo usuário**. Este agente
**nunca inventa preço de mercado**, nunca consulta catálogo externo e
nunca "avalia" uma peça. Item sem valor informado fica fora da soma e
aparece como *"sem valor informado"*, com alerta. Se você quer uma
avaliação de verdade, procure um avaliador/catálogo especializado — o
álbum só organiza os números que você registrou.

## A interface: um álbum de verdade

![print da interface](assets/print.png)

A página (`serve`) é um **álbum aberto**: lombada central com argolas,
páginas creme, **bolsos transparentes** por série com **selos de
picote** e **moedas redondas** douradas, espaços hachurados para as
peças que faltam e uma **lupa** grande na página direita que amplia a
peça tocada (nome, ano, raridade, conservação e valor informado).
Abas na página direita: **Lupa**, **Totais** (séries, raridades,
conservação, mais valiosas, alertas), **Duplicatas** e **Nova peça**
(formulário que guarda a peça e recalcula tudo via `POST /api/acervo`,
nesta máquina).

## Gráfico

![gráfico](assets/grafico.svg)

Página do álbum gerada pelo comando `grafico`: completude e valor total
informado por série, a partir da demo fictícia.

## Como rodar

Pré-requisito: Rust (`cargo`). Nenhuma crate é baixada — só stdlib.

```sh
make demo        # demonstração determinística offline (JSON)
make serve       # álbum em http://127.0.0.1:5920/
make test        # testes
make check       # testes + exemplo + gráfico conferido byte a byte

./bin/ara592 acervo exemplo/acervo.json   # analisa o seu acervo
./bin/ara592 grafico assets/grafico.svg   # regenera o gráfico
./bin/ara592 --version                    # ara592 1.0.0
```

### Formato do acervo (JSON)

```json
{
  "colecionador": "Seu nome",
  "series": [
    {"nome": "Selos clássicos do Brasil",
     "esperados": ["Olho de boi 30 réis", "Olho de boi 60 réis", "Olho de boi 90 réis"]}
  ],
  "itens": [
    {"nome": "Olho de boi 30 réis", "serie": "Selos clássicos do Brasil",
     "ano": 1843, "conservacao": "boa", "raridade": "muito rara",
     "valor_estimado_centavos": 850000, "quantidade": 1}
  ]
}
```

`valor_estimado_centavos` é opcional — omita quando não souber (ele
nunca será chutado por nós). Veja `exemplo/acervo.json` completo.

### Saída real do comando principal

`./bin/ara592 acervo exemplo/acervo.json` (acervo fictício de exemplo):

```
Acervo de Colecionadora fictícia (exemplo): 20 peças em 12 registros · valor total informado R$ 17.731,50

▣ Selos clássicos do Brasil — 4/6 (66,7% completa) · 5 peças · R$ 17.500,00
  faltam: Olho de boi 90 réis, Inclinado 30 réis

▣ Moedas do Plano Real — 5/7 (71,4% completa) · 11 peças · R$ 77,50
  faltam: 50 centavos 1994, 1 real 1994

▣ Selos comemorativos — 3/4 (75,0% completa) · 4 peças · R$ 154,00
  faltam: Ano Internacional da Criança 1979

Por raridade registrada:
  comum: 10 peça(s) · R$ 78,00
  incomum: 5 peça(s) · R$ 153,50
  rara: 3 peça(s) · R$ 2.800,00
  muito rara: 2 peça(s) · R$ 14.700,00

Duplicatas para troca (8 extras):
  1 centavo 1994 (Moedas do Plano Real) — 4 exemplares, 3 extra(s) · R$ 9,00
  1 real 1998 (bimetálica) (Moedas do Plano Real) — 3 exemplares, 2 extra(s) · R$ 36,00
  5 centavos 1994 (Moedas do Plano Real) — 2 exemplares, 1 extra(s) · R$ 2,50
  Inclinado 10 réis (Selos clássicos do Brasil) — 2 exemplares, 1 extra(s) · R$ 1.400,00
  Sesquicentenário 1972 (Selos comemorativos) — 2 exemplares, 1 extra(s) · R$ 22,00
⚠ 1 registro(s) sem valor informado — fora da soma (não estimamos preço)
⚠ "Vertical 10 réis" (Selos clássicos do Brasil) com conservação ruim — considere restaurar/proteger

(valores estimados informados por você; nenhum preço de mercado é inventado)
```

### Saída real da demo (trecho)

`./bin/ara592 demo` — determinística, offline, dados fictícios fixos
(referência 2026-12-15):

```json
{"agente":"ara592","referencia":"2026-12-15","demo":true,"itens":[{"nome":"Olho de boi 30 réis","serie":"Selos clássicos do Brasil","ano":1843,"conservacao":"boa","raridade":"muito rara","valor_estimado_centavos":850000,"quantidade":1}, ...],"analise":{...}}
```

## API local

Servidor apenas em `127.0.0.1:5920`, sem rede externa, sem CDN, sem
telemetria:

| Rota | O que devolve |
|---|---|
| `GET /` | o álbum (HTML) |
| `GET /api/health` | `{"ok":true,"agente":"ara592","porta":5920}` |
| `GET /api/demo` | demo fictícia + análise (JSON) |
| `POST /api/acervo` | recebe o acervo no formato acima e devolve a análise (séries, faltantes, duplicatas, totais, alertas) |

## Testes

```sh
make test
```

9 testes (4 de unidade no núcleo + 5 de integração): faltantes =
esperados − possuídos, item sem valor fora da soma, duplicatas/extras,
formatação de reais, demo e gráfico determinísticos, validação do
JSON de entrada e o servidor de verdade (health/demo/POST/página/404).

## Privacidade

Tudo roda na sua máquina: o servidor escuta **só em 127.0.0.1**, não há
conta, nuvem, CDN nem telemetria, e o seu acervo fica nos seus
arquivos. Os valores do seu acervo são seus — nada é consultado fora.

## Estrutura

```
src/nucleo.rs    acervo, séries, faltantes, duplicatas, totais
src/exemplo.rs   demo determinística fictícia
src/grafico.rs   SVG da página do álbum (determinístico)
src/web.rs       UI-objeto álbum + servidor HTTP stdlib
src/json.rs      JSON mínimo só com stdlib
src/main.rs      CLI demo/acervo/grafico/serve/--version
exemplo/         acervo.json de exemplo
assets/          logo.svg, print.png, demo.gif, grafico.svg
tools/           make_assets.py (PIL)
tests/           integração
```

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja `LICENSE`.

#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (900x520): álbum de selos/moedas
aberto, com bolsos transparentes, picotes e a lupa passeando pelas peças.
Dados vêm da saída real de `bin/ara592 demo`."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 900, 520
MESA, PAGINA, LOMBADA, TINTA, VERDE, OURO, VERMELHO = (
    (74, 52, 33), (247, 239, 218), (91, 58, 42), (61, 39, 24),
    (46, 111, 94), (184, 134, 43), (156, 58, 36))
CORES = [(46, 111, 94), (156, 58, 36), (49, 81, 125), (122, 74, 125)]


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def reais(centavos):
    if centavos is None:
        return "sem valor informado"
    return f"R$ {centavos/100:,.2f}".replace(",", "X").replace(".", ",").replace("X", ".")


def selo(d, x, y, w, h, cor, titulo, sub, faltante=False):
    d.rectangle([x, y, x + w, y + h], fill=(255, 253, 244),
                outline=(185, 168, 136))
    # picotes: furinhos nas bordas
    for px in range(x + 5, x + w, 9):
        d.ellipse([px - 2, y - 2, px + 2, y + 2], fill=PAGINA)
        d.ellipse([px - 2, y + h - 2, px + 2, y + h + 2], fill=PAGINA)
    for py in range(y + 5, y + h, 9):
        d.ellipse([x - 2, py - 2, x + 2, py + 2], fill=PAGINA)
        d.ellipse([x + w - 2, py - 2, x + w + 2, py + 2], fill=PAGINA)
    if faltante:
        for yy in range(y + 10, y + h - 8, 9):
            for xx in range(x + 10, x + w - 14, 9):
                d.line([xx, yy + 5, xx + 5, yy], fill=(203, 188, 146), width=2)
        d.rectangle([x + 6, y + 6, x + w - 6, y + h - 6],
                    outline=(185, 168, 136), width=2)
        d.text((x + w // 2, y + h // 2), "falta", font=fonte(13, True),
               fill=(107, 81, 56), anchor="mm")
    else:
        d.rectangle([x + 6, y + 6, x + w - 6, y + h - 6], fill=cor)
        palavras = [p if len(p) <= 10 else p[:9] + "…" for p in titulo.split()]
        linhas, atual = [], ""
        for p in palavras:
            if len(atual) + len(p) > 9:
                linhas.append(atual)
                atual = p
            else:
                atual = f"{atual} {p}".strip()
        linhas.append(atual)
        ty = y + h // 2 - 8 * len(linhas)
        for linha in linhas[:3]:
            d.text((x + w // 2, ty), linha, font=fonte(10, True),
                   fill=(255, 255, 255), anchor="mm")
            ty += 14
        d.text((x + w // 2, y + h - 15), sub, font=fonte(10),
               fill=(255, 255, 255), anchor="mm")


def moeda(d, cx, cy, r, titulo, sub):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(201, 161, 63),
              outline=(138, 106, 29), width=3)
    d.ellipse([cx - r + 6, cy - r + 6, cx + r - 6, cy + r - 6],
              outline=(242, 217, 140), width=2)
    d.text((cx, cy - 8), titulo, font=fonte(13, True),
           fill=(93, 68, 14), anchor="mm")
    d.text((cx, cy + 10), sub, font=fonte(10), fill=(93, 68, 14), anchor="mm")


def cena(demo, lupa_em=0):
    im = Image.new("RGB", (W, H), MESA)
    d = ImageDraw.Draw(im, "RGBA")
    d.text((W // 2, 30), "ARA 592 — Colecionismo", font=fonte(29, True),
           fill=(243, 234, 210), anchor="mm")
    d.text((W // 2, 56), "coleções, raridades, valores e organização do acervo",
           font=fonte(15), fill=(224, 210, 172), anchor="mm")
    # álbum aberto: duas páginas + lombada com argolas
    d.rounded_rectangle([50, 76, 434, 462], 8, fill=PAGINA,
                        outline=(138, 106, 61), width=2)
    d.rounded_rectangle([466, 76, 850, 462], 8, fill=PAGINA,
                        outline=(138, 106, 61), width=2)
    d.rectangle([434, 76, 466, 462], fill=LOMBADA)
    for i in range(5):
        cy = 112 + i * 80
        d.ellipse([442, cy - 8, 458, cy + 8], fill=PAGINA,
                  outline=(51, 32, 15), width=3)
    analise = demo["analise"]
    # página esquerda: bolsos com as peças de cada série
    y = 92
    posicoes = []
    for si, s in enumerate(analise["series"]):
        itens = [i for i in demo["itens"] if i["serie"] == s["nome"]]
        d.rectangle([66, y, 418, y + 112], fill=(255, 255, 255, 105),
                    outline=(185, 168, 136), width=2)
        d.text((74, y + 12), s["nome"], font=fonte(13, True),
               fill=(107, 81, 56), anchor="lm")
        d.text((410, y + 12),
               f"{s['possuidos']}/{s['esperados']} · "
               f"{str(s['completude_pct']).replace('.', ',')}%",
               font=fonte(12, True), fill=VERDE, anchor="rm")
        x = 78
        for it in itens[:4]:
            if "moeda" in it["serie"].lower():
                moeda(d, x + 34, y + 66, 32, it["nome"].split()[0],
                      str(it["ano"] or ""))
            else:
                selo(d, x, y + 26, 72, 80, CORES[si % len(CORES)],
                     it["nome"], str(it["ano"] or ""))
            posicoes.append((x + 36, y + 66, it))
            x += 84
        if s["faltantes"] and x < 340:
            selo(d, x, y + 26, 72, 80, CORES[si % len(CORES)], "", "",
                 faltante=True)
        y += 122
    # página direita: lupa sobre a peça da vez + totais
    cx, cy, peca = posicoes[lupa_em % len(posicoes)]
    lx, ly, r = 658, 196, 104
    d.ellipse([lx - r, ly - r, lx + r, ly + r], fill=(220, 238, 244, 120),
              outline=(122, 74, 33), width=11)
    d.line([lx + 74, ly + 74, lx + 138, ly + 138], fill=(91, 58, 42), width=24)
    d.text((lx, ly - 44), "sob a lupa", font=fonte(13), fill=(107, 81, 56),
           anchor="mm")
    palavras, linhas, atual = peca["nome"].split(), [], ""
    for p in palavras:
        if len(atual) + len(p) > 18:
            linhas.append(atual)
            atual = p
        else:
            atual = f"{atual} {p}".strip()
    linhas.append(atual)
    ty = ly - 22
    for linha in linhas[:2]:
        d.text((lx, ty), linha, font=fonte(17, True), fill=TINTA, anchor="mm")
        ty += 21
    d.text((lx, ty + 2),
           f"{peca['ano'] or 's/ ano'} · {peca['raridade']} · {peca['conservacao']}",
           font=fonte(12), fill=(107, 81, 56), anchor="mm")
    d.text((lx, ty + 28), reais(peca["valor_estimado_centavos"]),
           font=fonte(19, True), fill=VERDE, anchor="mm")
    # anel da lupa também sobre a peça na página esquerda
    d.ellipse([cx - 44, cy - 44, cx + 44, cy + 44],
              outline=(122, 74, 33), width=6)
    ty = 356
    for rotulo, valor in (
            ("peças no acervo", f"{analise['pecas']} ({analise['registros']} registros)"),
            ("valor total informado",
             reais(analise["valor_total_informado_centavos"])),
            ("extras duplicados p/ troca", str(analise["extras_total"]))):
        d.text((492, ty), rotulo, font=fonte(14), fill=TINTA, anchor="lm")
        d.text((824, ty), valor, font=fonte(14, True), fill=TINTA, anchor="rm")
        d.line([492, ty + 14, 824, ty + 14], fill=(201, 181, 134), width=1)
        ty += 30
    d.text((W // 2, 486),
           "valores informados por você — nenhum preço de mercado é inventado · 100% local",
           font=fonte(13), fill=(224, 210, 172), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara592"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 0).save(os.path.join(raiz, "assets/print.png"))
    quadros = [cena(demo, i) for i in (0, 1, 2, 4, 6, 8, 9, 0, 0)]
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=650, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif do ARA 123 com PIL.

Cena: laboratório escuro teal, vidro, neon ciano — a forma grande
desenhada como herói (vértices, apótema tracejado), sliders e
métricas. No GIF o polígono ganha lados (3 → 12) e abraça cada vez
mais área com a mesma volta. Números reais do núcleo.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 1280, 800
FUNDO = (2, 22, 20)
VIDRO = (8, 40, 38)
BORDA = (30, 100, 94)
TEXTO = (230, 255, 251)
SUAVE = (125, 211, 200)
CIANO = (34, 211, 238)
LIMA = (163, 230, 53)
NOMES = {3: "Triângulo", 4: "Quadrado", 5: "Pentágono", 6: "Hexágono",
         7: "Heptágono", 8: "Octógono", 9: "Eneágono", 10: "Decágono",
         11: "Undecágono", 12: "Dodecágono"}


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def fmt(n):
    texto = f"{n:.2f}".rstrip("0").rstrip(".")
    return texto.replace(".", ",")


def cena(lados, lado=4.0):
    apotema = lado / (2 * math.tan(math.pi / lados))
    area = lados * lado * apotema / 2
    perimetro = lados * lado
    angulo = (lados - 2) * 180 / lados
    img = Image.new("RGB", (L, A), FUNDO)
    dr = ImageDraw.Draw(img, "RGBA")
    dr.ellipse([780, -340, 1440, 300], fill=(6, 78, 74, 110))
    dr.ellipse([-280, 500, 420, 980], fill=(4, 48, 44, 100))
    dr.rounded_rectangle([48, 40, 118, 110], 18, fill=(13, 148, 136))
    dr.text((57, 60), "123", font=fonte(26, True), fill=(3, 33, 30))
    dr.text((136, 44), "Geometria Viva", font=fonte(38, True), fill=TEXTO)
    dr.text((138, 90), "Formas, ângulos e medidas que você pode puxar", font=fonte(20), fill=SUAVE)
    for i, rotulo in enumerate(["Laboratório", "API demo", "Saúde"]):
        x = 852 + i * 132
        dr.rounded_rectangle([x, 52, x + 120, 94], 21,
                             fill=LIMA if i == 0 else VIDRO, outline=BORDA)
        dr.text((x + 14, 62), rotulo, font=fonte(16, i == 0),
                fill=(3, 33, 30) if i == 0 else SUAVE)

    # palco com a forma herói
    dr.rounded_rectangle([48, 140, 716, 712], 24, fill=VIDRO, outline=BORDA, width=2)
    for gx in range(84, 700, 36):
        dr.line([(gx, 160), (gx, 596)], fill=(45, 212, 191, 26))
    for gy in range(176, 600, 36):
        dr.line([(68, gy), (696, gy)], fill=(45, 212, 191, 26))
    cx, cy, raio = 382, 382, 196
    pontos = []
    for i in range(lados):
        a = -math.pi / 2 + 2 * math.pi * i / lados
        pontos.append((cx + raio * math.cos(a), cy + raio * math.sin(a)))
    dr.polygon(pontos, fill=(34, 211, 238, 56), outline=CIANO, width=5)
    meio = ((pontos[0][0] + pontos[1][0]) / 2, (pontos[0][1] + pontos[1][1]) / 2)
    for t in range(0, 20, 2):
        p1 = (cx + (meio[0] - cx) * t / 20, cy + (meio[1] - cy) * t / 20)
        p2 = (cx + (meio[0] - cx) * (t + 1) / 20, cy + (meio[1] - cy) * (t + 1) / 20)
        dr.line([p1, p2], fill=LIMA, width=3)
    dr.line([(cx, cy), pontos[0]], fill=SUAVE, width=2)
    for px, py in pontos:
        dr.ellipse([px - 9, py - 9, px + 9, py + 9], fill=TEXTO, outline=(13, 148, 136), width=3)
    dr.ellipse([cx - 6, cy - 6, cx + 6, cy + 6], fill=LIMA)
    dr.text((cx + 16, cy - 64), "apótema", font=fonte(17), fill=LIMA)
    nome = f"{NOMES[lados]} regular"
    largura_nome = dr.textlength(nome, font=fonte(32, True))
    dr.text(((716 + 48 - largura_nome) / 2, 616), nome, font=fonte(32, True), fill=TEXTO)
    sub = f"{lados} lados de {fmt(lado)} · ângulo interno de {fmt(angulo)}°"
    largura_sub = dr.textlength(sub, font=fonte(19))
    dr.text(((716 + 48 - largura_sub) / 2, 658), sub, font=fonte(19), fill=SUAVE)

    # controles e métricas
    dr.rounded_rectangle([744, 140, 1232, 712], 24, fill=VIDRO, outline=BORDA, width=2)
    for i, rotulo in enumerate(["Polígono", "Círculo", "Retângulo", "Triângulo"]):
        x = 776 + i * 112
        dr.rounded_rectangle([x, 166, x + 104, 206], 20,
                             fill=CIANO if i == 0 else (10, 50, 48), outline=BORDA)
        dr.text((x + 12, 176), rotulo, font=fonte(15, i == 0),
                fill=(3, 33, 30) if i == 0 else SUAVE)
    for i, (rotulo, valor, fracao) in enumerate([
            ("Lados", str(lados), (lados - 3) / 9),
            ("Lado", fmt(lado), (lado - 1) / 19)]):
        y = 238 + i * 84
        dr.text((776, y), rotulo, font=fonte(18), fill=SUAVE)
        dr.text((1160, y - 4), valor, font=fonte(24, True), fill=TEXTO)
        dr.rounded_rectangle([776, y + 36, 1200, y + 46], 5, fill=(16, 66, 62))
        fim = 776 + int(424 * fracao)
        dr.rounded_rectangle([776, y + 36, max(fim, 786), y + 46], 5, fill=CIANO)
        dr.ellipse([fim - 11, y + 30, fim + 11, y + 52], fill=TEXTO, outline=CIANO, width=3)
    metricas = [("ÁREA", fmt(area), LIMA), ("PERÍMETRO", fmt(perimetro), TEXTO),
                ("APÓTEMA", fmt(apotema), TEXTO), ("ÂNGULO INTERNO", fmt(angulo) + "°", TEXTO)]
    for i, (rotulo, valor, cor) in enumerate(metricas):
        x = 776 + (i % 2) * 216
        y = 420 + (i // 2) * 118
        dr.rounded_rectangle([x, y, x + 200, y + 102], 18, fill=(4, 30, 28), outline=BORDA)
        dr.text((x + 20, y + 16), rotulo, font=fonte(14, True), fill=SUAVE)
        dr.text((x + 20, y + 40), valor, font=fonte(40, True), fill=cor)
    dr.rounded_rectangle([776, 664, 1200, 692], 8, fill=(34, 211, 238, 30))
    dr.text((792, 668), "Área = perímetro × apótema ÷ 2", font=fonte(17), fill=CIANO)
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(6).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(n) for n in (3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=520, loop=0)
    print("print.png e demo.gif gerados")


if __name__ == "__main__":
    main()

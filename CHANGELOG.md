# Changelog

## 1.0.0 — 2026-12-16

- Lançamento do ARA 123 Geometria Viva (família 1xx Fundamentos & Aprendizado).
- Núcleo: retângulo/quadrado, triângulo por lados (Heron, ângulos pela lei
  dos cossenos, classificação), círculo, polígono regular (apótema, ângulo
  interno), trapézio isósceles e Pitágoras — cada um com leitura em português.
- Moral da mesma volta: áreas com perímetro 24 do triângulo ao círculo.
- CLI `demo`, `calcular` (JSON), `poligono`, `circulo`, `retangulo`,
  `triangulo`, `trapezio`, `pitagoras`, `grafico`, `serve`, `--version`.
- Painel web local em 127.0.0.1:1230: escuro teal, vidro, neon ciano,
  forma grande desenhada como herói e sliders de lados/tamanho/altura
  recalculando área/perímetro/ângulo ao vivo.
- API JSON: `GET /api/health`, `GET /api/demo`, `POST /api/calcular`.
- Rust só com a biblioteca padrão, zero crates externas.

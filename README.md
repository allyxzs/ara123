<p align="center"><img src="assets/demo.gif" alt="ARA 123 em ação: o polígono ganhando lados e abraçando mais área" width="880"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 123" width="96"></p>

# ARA 123 · Geometria Viva

> **Formas que você pode puxar pelos vértices.**

Formas, ângulos e medidas com visualizações: área, perímetro, ângulo
interno, apótema, fórmula de Heron e Pitágoras — cada resultado com a
leitura em português do porquê. E a moral que amarra tudo: **com a mesma
volta, quanto mais redonda a forma, mais área ela abraça** (é por isso
que a abelha faz favo hexagonal).

Família **1xx Fundamentos & Aprendizado** dos agentes ARA. Local e
privado: roda só na sua máquina, em `127.0.0.1:1230`, sem rede externa,
sem telemetria, Rust só com a biblioteca padrão (zero crates).

## O que ele faz

- **Seis formas medidas de verdade**: retângulo/quadrado (diagonal por
  Pitágoras), triângulo por lados (Heron + ângulos pela lei dos cossenos
  + classificação equilátero/isósceles/escaleno e acutângulo/retângulo/
  obtusângulo), círculo, polígono regular de 3 a 100 lados (apótema,
  raio circunscrito, ângulo interno), trapézio isósceles e o clássico
  3-4-5 de conferir esquadro com trena.
- **Validação honesta**: lados que não fecham triângulo são recusados com
  a desigualdade triangular explicada.
- **Mesma volta, áreas diferentes**: perímetro 24 guarda 27,71 no
  triângulo, 36 no quadrado, 41,57 no hexágono e 45,84 no círculo.
- **Laboratório interativo**: sliders de lados/tamanho/altura
  redesenham a forma grande (vértices, apótema tracejado) e recalculam
  área, perímetro e ângulo interno ao vivo.

## Demonstração (saída real, determinística)

```text
ARA 123 · Geometria Viva — demo de 2026-12-16

▸ Terreno da casa (12 m × 8 m) — retângulo
  área 96 · perímetro 40
  base: 12
  altura: 8
  diagonal: 14,42
  ângulos internos: 4 × 90°
  Área é base × altura (12 × 8 = 96): quantos quadradinhos de 1×1 cabem dentro. Perímetro é a volta completa: 40. A diagonal 14,42 sai de Pitágoras.

▸ Pizza grande (raio 15 cm) — círculo
  área 706,86 · perímetro 94,25
  raio: 15
  diâmetro: 30
  circunferência: 94,25
  π usado: 3,14159265…
  Dobrar o raio quadruplica a área (π·r²) mas só dobra a volta (2·π·r). É por isso que pizza grande rende muito mais que duas pequenas: uma de raio 15 tem área 706,86, duas de raio 7,5 somam 353,43.

▸ Placa hexagonal do favo (lado 4 cm) — hexágono regular (6 lados)
  área 41,57 · perímetro 24
  lado: 4
  apótema: 3,46
  raio circunscrito: 4
  ângulo interno: 120° (soma 720°)
  Todo polígono regular é um leque de 6 triângulos iguais: área = perímetro × apótema ÷ 2. Com mais lados e o mesmo perímetro, a forma se aproxima do círculo — que é o campeão de área por volta.

▸ Telhado triangular (lados 5, 5 e 6 m) — triângulo isósceles (2 lados iguais), acutângulo (todos menores que 90°)
  área 12 · perímetro 16
  lados: 5 · 5 · 6
  ângulos: 53,13° · 53,13° · 73,74° (somam 180°)
  altura sobre o lado a: 4,8
  Área pela fórmula de Heron: 12. Repare que os três ângulos somam sempre 180° — é o fato mais útil da geometria plana.

▸ Mesa trapézio (bases 10 e 6, altura 4) — trapézio isósceles
  área 32 · perímetro 24,94
  base maior: 10
  base menor: 6
  altura: 4
  lado inclinado: 4,47
  Área do trapézio é a média das bases vezes a altura: imagine um retângulo com a base do meio-termo.

▸ Conferir o esquadro da parede (trena 3-4-5) — triângulo retângulo (Pitágoras)
  área 6 · perímetro 12
  catetos: 3 e 4
  hipotenusa: 5
  conferência: 3² + 4² = 25 = 5²
  a² + b² = c²: o quadrado sobre a hipotenusa tem a mesma área que os dois quadrados sobre os catetos somados. Serve para conferir se uma parede está no esquadro com a trena 3-4-5.

Mesmo perímetro, áreas diferentes: com volta 24, o triângulo equilátero guarda 27,71, o quadrado 36, o hexágono 41,57 e o círculo 45,84. Quanto mais redonda a forma, mais área ela abraça.
```

## Painel web

![Print do painel do ARA 123](assets/print.png)

Escuro teal, vidro, neon ciano, a forma desenhada como herói sobre a
grade milimetrada. Alterne polígono/círculo/retângulo/triângulo nas
pílulas e arraste os sliders. Suba com `./bin/ara123 serve` e abra
http://127.0.0.1:1230/.

## Gráfico gerado pelo próprio código

![Mesma volta, áreas diferentes](assets/grafico.svg)

`assets/grafico.svg` é gerado pelo comando `grafico`, byte a byte
determinístico (o `make check` confere com `diff`).

## Como rodar

Requer Rust (cargo). Sem baixar crate nenhuma:

```bash
./bin/ara123 demo                        # demonstração offline
./bin/ara123 demo --json                 # a mesma demo em JSON
./bin/ara123 calcular exemplo/forma.json # forma descrita em JSON
./bin/ara123 poligono 6 4                # hexágono de lado 4
./bin/ara123 circulo 15                  # pizza de raio 15
./bin/ara123 triangulo 3 4 5             # o clássico
./bin/ara123 retangulo 12 8
./bin/ara123 trapezio 10 6 4
./bin/ara123 pitagoras 3 4
./bin/ara123 grafico > assets/grafico.svg
./bin/ara123 serve                       # laboratório em 127.0.0.1:1230
./bin/ara123 --version
make test                                # suíte de testes
make check                               # testes + gráfico + demo + exemplo
```

## API JSON (só local)

| Rota | Método | O que devolve |
| --- | --- | --- |
| `/api/health` | GET | `{"ok":true,"agente":"ara123","porta":1230,...}` |
| `/api/demo` | GET | demo completa (formas do cotidiano) |
| `/api/calcular` | POST | `{"forma":"poligono","lados":6,"lado":4}` → área, perímetro, detalhes, leitura |

Formas aceitas: `retangulo` (base, altura), `triangulo` (a, b, c),
`circulo` (raio), `poligono` (lados, lado), `trapezio` (baseMaior,
baseMenor, altura), `pitagoras` (cateto1, cateto2).

## Testes

```bash
cargo test
```

Cobrem o núcleo (áreas/ângulos/classificações/validações), a moral da
mesma volta, demo/gráfico determinísticos, o servidor
(health/demo/POST/página/404) e a CLI de ponta a ponta.

## Privacidade

Nada sai desta máquina: o servidor escuta só em `127.0.0.1`, não há CDN,
fonte externa, analytics nem chamada de rede.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).

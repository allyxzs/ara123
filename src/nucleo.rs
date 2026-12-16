//! Núcleo do ARA 123 Geometria Viva: formas, ângulos e medidas com
//! visualizações — área, perímetro, ângulos internos, Pitágoras e a
//! leitura em português de cada resultado. Só stdlib, zero crates.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use crate::json::Valor;

pub const VERSAO: &str = "1.0.0";
pub const PORTA_PADRAO: u16 = 1230;
pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Debug, Clone, PartialEq)]
pub struct Medida {
    pub forma: String,
    pub area: f64,
    pub perimetro: f64,
    pub detalhes: Vec<(String, String)>,
    pub leitura: String,
}

fn positivo(nome: &str, valor: f64) -> Result<f64, String> {
    if !valor.is_finite() || valor <= 0.0 {
        return Err(format!("{nome} precisa ser um número maior que zero"));
    }
    Ok(valor)
}

pub fn fmt(n: f64) -> String {
    let texto = format!("{n:.2}");
    let texto = texto.trim_end_matches('0').trim_end_matches('.').to_string();
    texto.replace('.', ",")
}

pub fn retangulo(base: f64, altura: f64) -> Result<Medida, String> {
    let (base, altura) = (positivo("base", base)?, positivo("altura", altura)?);
    let diagonal = (base * base + altura * altura).sqrt();
    Ok(Medida {
        forma: if (base - altura).abs() < 1e-9 {
            "quadrado".into()
        } else {
            "retângulo".into()
        },
        area: base * altura,
        perimetro: 2.0 * (base + altura),
        detalhes: vec![
            ("base".into(), fmt(base)),
            ("altura".into(), fmt(altura)),
            ("diagonal".into(), fmt(diagonal)),
            ("ângulos internos".into(), "4 × 90°".into()),
        ],
        leitura: format!(
            "Área é base × altura ({} × {} = {}): quantos quadradinhos de 1×1 cabem dentro. \
             Perímetro é a volta completa: {}. A diagonal {} sai de Pitágoras.",
            fmt(base),
            fmt(altura),
            fmt(base * altura),
            fmt(2.0 * (base + altura)),
            fmt(diagonal)
        ),
    })
}

pub fn triangulo_lados(a: f64, b: f64, c: f64) -> Result<Medida, String> {
    let (a, b, c) = (
        positivo("lado a", a)?,
        positivo("lado b", b)?,
        positivo("lado c", c)?,
    );
    if a + b <= c || a + c <= b || b + c <= a {
        return Err(format!(
            "lados {}, {} e {} não fecham um triângulo: cada lado precisa ser \
             menor que a soma dos outros dois (desigualdade triangular)",
            fmt(a),
            fmt(b),
            fmt(c)
        ));
    }
    let s = (a + b + c) / 2.0;
    let area = (s * (s - a) * (s - b) * (s - c)).sqrt(); // Heron
    let angulo = |x: f64, y: f64, oposto: f64| {
        ((x * x + y * y - oposto * oposto) / (2.0 * x * y))
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
    };
    let (aa, ab, ac) = (angulo(b, c, a), angulo(a, c, b), angulo(a, b, c));
    let lados = if (a - b).abs() < 1e-9 && (b - c).abs() < 1e-9 {
        "equilátero (3 lados iguais)"
    } else if (a - b).abs() < 1e-9 || (b - c).abs() < 1e-9 || (a - c).abs() < 1e-9 {
        "isósceles (2 lados iguais)"
    } else {
        "escaleno (todos diferentes)"
    };
    let maior = aa.max(ab).max(ac);
    let angulos_tipo = if (maior - 90.0).abs() < 0.01 {
        "retângulo (um ângulo de 90°)"
    } else if maior > 90.0 {
        "obtusângulo (um ângulo maior que 90°)"
    } else {
        "acutângulo (todos menores que 90°)"
    };
    Ok(Medida {
        forma: format!("triângulo {lados}, {angulos_tipo}"),
        area,
        perimetro: a + b + c,
        detalhes: vec![
            ("lados".into(), format!("{} · {} · {}", fmt(a), fmt(b), fmt(c))),
            (
                "ângulos".into(),
                format!("{}° · {}° · {}° (somam 180°)", fmt(aa), fmt(ab), fmt(ac)),
            ),
            ("altura sobre o lado a".into(), fmt(2.0 * area / a)),
        ],
        leitura: format!(
            "Área pela fórmula de Heron: {}. Repare que os três ângulos somam \
             sempre 180° — é o fato mais útil da geometria plana.",
            fmt(area)
        ),
    })
}

pub fn circulo(raio: f64) -> Result<Medida, String> {
    let raio = positivo("raio", raio)?;
    Ok(Medida {
        forma: "círculo".into(),
        area: PI * raio * raio,
        perimetro: 2.0 * PI * raio,
        detalhes: vec![
            ("raio".into(), fmt(raio)),
            ("diâmetro".into(), fmt(2.0 * raio)),
            ("circunferência".into(), fmt(2.0 * PI * raio)),
            ("π usado".into(), "3,14159265…".into()),
        ],
        leitura: format!(
            "Dobrar o raio quadruplica a área (π·r²) mas só dobra a volta (2·π·r). \
             É por isso que pizza grande rende muito mais que duas pequenas: \
             uma de raio {} tem área {}, duas de raio {} somam {}.",
            fmt(raio),
            fmt(PI * raio * raio),
            fmt(raio / 2.0),
            fmt(2.0 * PI * (raio / 2.0) * (raio / 2.0))
        ),
    })
}

pub fn nome_poligono(lados: u32) -> &'static str {
    match lados {
        3 => "triângulo",
        4 => "quadrado",
        5 => "pentágono",
        6 => "hexágono",
        7 => "heptágono",
        8 => "octógono",
        9 => "eneágono",
        10 => "decágono",
        11 => "undecágono",
        12 => "dodecágono",
        _ => "polígono",
    }
}

pub fn poligono_regular(lados: u32, lado: f64) -> Result<Medida, String> {
    if !(3..=100).contains(&lados) {
        return Err("lados precisa estar entre 3 e 100".into());
    }
    let lado = positivo("lado", lado)?;
    let n = lados as f64;
    let apotema = lado / (2.0 * (PI / n).tan());
    let area = n * lado * apotema / 2.0;
    let angulo_interno = (n - 2.0) * 180.0 / n;
    let raio_circunscrito = lado / (2.0 * (PI / n).sin());
    Ok(Medida {
        forma: format!("{} regular ({} lados)", nome_poligono(lados), lados),
        area,
        perimetro: n * lado,
        detalhes: vec![
            ("lado".into(), fmt(lado)),
            ("apótema".into(), fmt(apotema)),
            ("raio circunscrito".into(), fmt(raio_circunscrito)),
            (
                "ângulo interno".into(),
                format!("{}° (soma {}°)", fmt(angulo_interno), fmt((n - 2.0) * 180.0)),
            ),
        ],
        leitura: format!(
            "Todo polígono regular é um leque de {} triângulos iguais: área = \
             perímetro × apótema ÷ 2. Com mais lados e o mesmo perímetro, a \
             forma se aproxima do círculo — que é o campeão de área por volta.",
            lados
        ),
    })
}

pub fn trapezio(base_maior: f64, base_menor: f64, altura: f64) -> Result<Medida, String> {
    let (base_maior, base_menor, altura) = (
        positivo("base maior", base_maior)?,
        positivo("base menor", base_menor)?,
        positivo("altura", altura)?,
    );
    let projecao = (base_maior - base_menor).abs() / 2.0;
    let lado_inclinado = (projecao * projecao + altura * altura).sqrt();
    Ok(Medida {
        forma: "trapézio isósceles".into(),
        area: (base_maior + base_menor) * altura / 2.0,
        perimetro: base_maior + base_menor + 2.0 * lado_inclinado,
        detalhes: vec![
            ("base maior".into(), fmt(base_maior)),
            ("base menor".into(), fmt(base_menor)),
            ("altura".into(), fmt(altura)),
            ("lado inclinado".into(), fmt(lado_inclinado)),
        ],
        leitura: "Área do trapézio é a média das bases vezes a altura: \
                  imagine um retângulo com a base do meio-termo."
            .into(),
    })
}

pub fn pitagoras(cateto1: f64, cateto2: f64) -> Result<Medida, String> {
    let (cateto1, cateto2) = (
        positivo("cateto 1", cateto1)?,
        positivo("cateto 2", cateto2)?,
    );
    let hipotenusa = (cateto1 * cateto1 + cateto2 * cateto2).sqrt();
    Ok(Medida {
        forma: "triângulo retângulo (Pitágoras)".into(),
        area: cateto1 * cateto2 / 2.0,
        perimetro: cateto1 + cateto2 + hipotenusa,
        detalhes: vec![
            ("catetos".into(), format!("{} e {}", fmt(cateto1), fmt(cateto2))),
            ("hipotenusa".into(), fmt(hipotenusa)),
            (
                "conferência".into(),
                format!(
                    "{}² + {}² = {} = {}²",
                    fmt(cateto1),
                    fmt(cateto2),
                    fmt(cateto1 * cateto1 + cateto2 * cateto2),
                    fmt(hipotenusa)
                ),
            ),
        ],
        leitura: "a² + b² = c²: o quadrado sobre a hipotenusa tem a mesma área \
                  que os dois quadrados sobre os catetos somados. Serve para \
                  conferir se uma parede está no esquadro com a trena 3-4-5."
            .into(),
    })
}

/// Vértices de um polígono regular inscrito num círculo (para desenhar).
pub fn vertices_poligono(lados: u32, raio: f64, cx: f64, cy: f64) -> Vec<(f64, f64)> {
    (0..lados)
        .map(|i| {
            let angulo = -PI / 2.0 + 2.0 * PI * i as f64 / lados as f64;
            (cx + raio * angulo.cos(), cy + raio * angulo.sin())
        })
        .collect()
}

fn numero(campos: &BTreeMap<String, Valor>, nome: &str, padrao: f64) -> f64 {
    match campos.get(nome) {
        Some(Valor::Numero(n)) => *n,
        _ => padrao,
    }
}

/// Despacha um pedido plano {"forma":"poligono","lados":6,"lado":4}.
pub fn calcular(campos: &BTreeMap<String, Valor>) -> Result<Medida, String> {
    let forma = match campos.get("forma") {
        Some(Valor::Texto(t)) => t.to_lowercase(),
        _ => "poligono".to_string(),
    };
    match forma.as_str() {
        "retangulo" | "retângulo" | "quadrado" => {
            retangulo(numero(campos, "base", 8.0), numero(campos, "altura", 5.0))
        }
        "triangulo" | "triângulo" => triangulo_lados(
            numero(campos, "a", 3.0),
            numero(campos, "b", 4.0),
            numero(campos, "c", 5.0),
        ),
        "circulo" | "círculo" => circulo(numero(campos, "raio", 10.0)),
        "poligono" | "polígono" => poligono_regular(
            numero(campos, "lados", 6.0).round() as u32,
            numero(campos, "lado", 4.0),
        ),
        "trapezio" | "trapézio" => trapezio(
            numero(campos, "baseMaior", 10.0),
            numero(campos, "baseMenor", 6.0),
            numero(campos, "altura", 4.0),
        ),
        "pitagoras" | "pitágoras" => pitagoras(
            numero(campos, "cateto1", 3.0),
            numero(campos, "cateto2", 4.0),
        ),
        outra => Err(format!(
            "forma desconhecida: {outra} (use retangulo, triangulo, circulo, \
             poligono, trapezio ou pitagoras)"
        )),
    }
}

pub fn medida_json(medida: &Medida) -> String {
    let detalhes: Vec<String> = medida
        .detalhes
        .iter()
        .map(|(k, v)| format!("{}:{}", crate::json::texto(k), crate::json::texto(v)))
        .collect();
    format!(
        "{{\"forma\":{},\"area\":{:.4},\"perimetro\":{:.4},\"detalhes\":{{{}}},\"leitura\":{}}}",
        crate::json::texto(&medida.forma),
        medida.area,
        medida.perimetro,
        detalhes.join(","),
        crate::json::texto(&medida.leitura)
    )
}

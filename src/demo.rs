//! Demo determinística offline: as formas do cotidiano medidas —
//! terreno, pizza, placa hexagonal, telhado e a trena 3-4-5.

use crate::nucleo::{
    circulo, fmt, pitagoras, poligono_regular, retangulo, trapezio, triangulo_lados,
    Medida, DATA_REFERENCIA,
};

pub struct ItemDemo {
    pub rotulo: &'static str,
    pub medida: Medida,
}

pub fn itens_demo() -> Vec<ItemDemo> {
    vec![
        ItemDemo {
            rotulo: "Terreno da casa (12 m × 8 m)",
            medida: retangulo(12.0, 8.0).unwrap(),
        },
        ItemDemo {
            rotulo: "Pizza grande (raio 15 cm)",
            medida: circulo(15.0).unwrap(),
        },
        ItemDemo {
            rotulo: "Placa hexagonal do favo (lado 4 cm)",
            medida: poligono_regular(6, 4.0).unwrap(),
        },
        ItemDemo {
            rotulo: "Telhado triangular (lados 5, 5 e 6 m)",
            medida: triangulo_lados(5.0, 5.0, 6.0).unwrap(),
        },
        ItemDemo {
            rotulo: "Mesa trapézio (bases 10 e 6, altura 4)",
            medida: trapezio(10.0, 6.0, 4.0).unwrap(),
        },
        ItemDemo {
            rotulo: "Conferir o esquadro da parede (trena 3-4-5)",
            medida: pitagoras(3.0, 4.0).unwrap(),
        },
    ]
}

pub fn demo_json() -> String {
    let itens: Vec<String> = itens_demo()
        .iter()
        .map(|item| {
            format!(
                "{{\"rotulo\":{},\"medida\":{}}}",
                crate::json::texto(item.rotulo),
                crate::nucleo::medida_json(&item.medida)
            )
        })
        .collect();
    format!(
        "{{\"agente\":\"ara123\",\"dataReferencia\":\"{DATA_REFERENCIA}\",\"itens\":[{}]}}",
        itens.join(",")
    )
}

pub fn relatorio_demo() -> String {
    let mut linhas = vec![format!(
        "ARA 123 · Geometria Viva — demo de {DATA_REFERENCIA}"
    )];
    for item in itens_demo() {
        let m = &item.medida;
        linhas.push(String::new());
        linhas.push(format!("▸ {} — {}", item.rotulo, m.forma));
        linhas.push(format!(
            "  área {} · perímetro {}",
            fmt(m.area),
            fmt(m.perimetro)
        ));
        for (chave, valor) in &m.detalhes {
            linhas.push(format!("  {chave}: {valor}"));
        }
        linhas.push(format!("  {}", m.leitura));
    }
    linhas.push(String::new());
    linhas.push(
        "Mesmo perímetro, áreas diferentes: com volta 24, o triângulo equilátero \
         guarda 27,71, o quadrado 36, o hexágono 41,57 e o círculo 45,84. \
         Quanto mais redonda a forma, mais área ela abraça."
            .into(),
    );
    linhas.join("\n") + "\n"
}

/// Áreas com o mesmo perímetro (24) — a moral da demo e do gráfico.
pub fn areas_mesmo_perimetro() -> Vec<(String, f64)> {
    let perimetro = 24.0;
    vec![
        (
            "triângulo".into(),
            poligono_regular(3, perimetro / 3.0).unwrap().area,
        ),
        (
            "quadrado".into(),
            poligono_regular(4, perimetro / 4.0).unwrap().area,
        ),
        (
            "pentágono".into(),
            poligono_regular(5, perimetro / 5.0).unwrap().area,
        ),
        (
            "hexágono".into(),
            poligono_regular(6, perimetro / 6.0).unwrap().area,
        ),
        (
            "octógono".into(),
            poligono_regular(8, perimetro / 8.0).unwrap().area,
        ),
        (
            "círculo".into(),
            circulo(perimetro / (2.0 * std::f64::consts::PI))
                .unwrap()
                .area,
        ),
    ]
}

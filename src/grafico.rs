//! SVG determinístico gerado pelo próprio código: as formas de mesmo
//! perímetro (24) desenhadas em escala, com a área de cada uma —
//! quanto mais redonda, mais área a mesma volta abraça.

use crate::demo::areas_mesmo_perimetro;
use crate::nucleo::{fmt, vertices_poligono, DATA_REFERENCIA};

pub fn gerar_grafico() -> String {
    let areas = areas_mesmo_perimetro();
    let lados = [3u32, 4, 5, 6, 8, 0]; // 0 = círculo
    let (l, a) = (880, 460);
    let mut partes = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{a}\" \
             viewBox=\"0 0 {l} {a}\" role=\"img\">"
        ),
        "<defs><linearGradient id=\"fundo\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#03211e\"/><stop offset=\"1\" stop-color=\"#063a36\"/>\
         </linearGradient><linearGradient id=\"forma\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#22d3ee\" stop-opacity=\".55\"/>\
         <stop offset=\"1\" stop-color=\"#0e7490\" stop-opacity=\".25\"/></linearGradient></defs>"
            .into(),
        format!("<rect width=\"{l}\" height=\"{a}\" rx=\"18\" fill=\"url(#fundo)\"/>"),
        "<text x=\"48\" y=\"44\" font-family=\"DejaVu Sans, sans-serif\" font-size=\"24\" \
         font-weight=\"bold\" fill=\"#e6fffb\">ARA 123 · mesma volta (24), áreas diferentes</text>"
            .into(),
        format!(
            "<text x=\"48\" y=\"68\" font-family=\"DejaVu Sans, sans-serif\" font-size=\"14\" \
             fill=\"#7dd3c8\">quanto mais redonda a forma, mais área ela abraça · demo de {DATA_REFERENCIA}</text>"
        ),
    ];
    let raio_desenho = 74.0;
    let cy = 218.0;
    for (i, ((nome, area), n_lados)) in areas.iter().zip(lados.iter()).enumerate() {
        let cx = 92.0 + i as f64 * 140.0;
        if *n_lados == 0 {
            partes.push(format!(
                "<circle cx=\"{cx:.0}\" cy=\"{cy:.0}\" r=\"{raio_desenho:.0}\" fill=\"url(#forma)\" \
                 stroke=\"#a3e635\" stroke-width=\"3\"/>"
            ));
        } else {
            let pontos: Vec<String> = vertices_poligono(*n_lados, raio_desenho, cx, cy)
                .iter()
                .map(|(x, y)| format!("{x:.1},{y:.1}"))
                .collect();
            partes.push(format!(
                "<polygon points=\"{}\" fill=\"url(#forma)\" stroke=\"#22d3ee\" \
                 stroke-width=\"3\" stroke-linejoin=\"round\"/>",
                pontos.join(" ")
            ));
        }
        partes.push(format!(
            "<text x=\"{cx:.0}\" y=\"338\" text-anchor=\"middle\" \
             font-family=\"DejaVu Sans, sans-serif\" font-size=\"15\" fill=\"#e6fffb\">{nome}</text>"
        ));
        partes.push(format!(
            "<text x=\"{cx:.0}\" y=\"368\" text-anchor=\"middle\" \
             font-family=\"DejaVu Sans, sans-serif\" font-size=\"22\" font-weight=\"bold\" \
             fill=\"{}\">{}</text>",
            if *n_lados == 0 { "#a3e635" } else { "#22d3ee" },
            fmt(*area)
        ));
        partes.push(format!(
            "<text x=\"{cx:.0}\" y=\"390\" text-anchor=\"middle\" \
             font-family=\"DejaVu Sans, sans-serif\" font-size=\"12\" fill=\"#7dd3c8\">área</text>"
        ));
    }
    partes.push(
        "<text x=\"48\" y=\"432\" font-family=\"DejaVu Sans, sans-serif\" font-size=\"14\" \
         fill=\"#7dd3c8\">É por isso que abelha faz favo hexagonal e bolha de sabão é redonda: \
         natureza economizando parede.</text>"
            .into(),
    );
    partes.push("</svg>".into());
    partes.join("\n") + "\n"
}

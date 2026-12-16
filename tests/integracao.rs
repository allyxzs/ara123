use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;

use ara123::demo::{areas_mesmo_perimetro, demo_json, relatorio_demo};
use ara123::grafico::gerar_grafico;
use ara123::json::parse_objeto;
use ara123::nucleo::{
    calcular, circulo, pitagoras, poligono_regular, retangulo, trapezio,
    triangulo_lados, vertices_poligono, PORTA_PADRAO,
};
use ara123::servidor::servir_em;
use ara123::web::pagina_html;

fn perto(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn retangulo_e_quadrado() {
    let m = retangulo(12.0, 8.0).unwrap();
    assert!(perto(m.area, 96.0));
    assert!(perto(m.perimetro, 40.0));
    assert_eq!(retangulo(5.0, 5.0).unwrap().forma, "quadrado");
    assert!(retangulo(0.0, 5.0).is_err());
}

#[test]
fn triangulo_345_e_heron() {
    let m = triangulo_lados(3.0, 4.0, 5.0).unwrap();
    assert!(perto(m.area, 6.0));
    assert!(perto(m.perimetro, 12.0));
    assert!(m.forma.contains("retângulo"));
    assert!(m.detalhes.iter().any(|(_, v)| v.contains("90")));
}

#[test]
fn triangulo_impossivel_e_recusado() {
    let erro = triangulo_lados(1.0, 2.0, 10.0).unwrap_err();
    assert!(erro.contains("desigualdade triangular"));
}

#[test]
fn circulo_area_e_volta() {
    let m = circulo(15.0).unwrap();
    assert!(perto(m.area, 706.86));
    assert!(perto(m.perimetro, 94.25));
}

#[test]
fn poligono_regular_hexagono() {
    let m = poligono_regular(6, 4.0).unwrap();
    assert!(perto(m.area, 41.57));
    assert!(perto(m.perimetro, 24.0));
    assert!(m.forma.contains("hexágono"));
    assert!(m.detalhes.iter().any(|(_, v)| v.contains("120")));
    assert!(poligono_regular(2, 4.0).is_err());
}

#[test]
fn trapezio_e_pitagoras() {
    assert!(perto(trapezio(10.0, 6.0, 4.0).unwrap().area, 32.0));
    let m = pitagoras(3.0, 4.0).unwrap();
    assert!(m.detalhes.iter().any(|(k, v)| k == "hipotenusa" && v == "5"));
}

#[test]
fn mesma_volta_area_cresce_com_redondeza() {
    let areas = areas_mesmo_perimetro();
    for janela in areas.windows(2) {
        assert!(janela[1].1 > janela[0].1, "{areas:?}");
    }
    assert!(perto(areas[0].1, 27.71));
    assert!(perto(areas[5].1, 45.84));
}

#[test]
fn vertices_do_poligono() {
    let v = vertices_poligono(6, 100.0, 0.0, 0.0);
    assert_eq!(v.len(), 6);
    assert!(perto(v[0].1, -100.0)); // primeiro vértice no topo
}

#[test]
fn calcular_despacha_json() {
    let campos = parse_objeto(r#"{"forma":"poligono","lados":6,"lado":4}"#).unwrap();
    assert!(perto(calcular(&campos).unwrap().area, 41.57));
    let campos = parse_objeto(r#"{"forma":"circulo","raio":10}"#).unwrap();
    assert!(perto(calcular(&campos).unwrap().area, 314.16));
    let campos = parse_objeto(r#"{"forma":"esfera"}"#).unwrap();
    assert!(calcular(&campos).is_err());
    assert!(parse_objeto("não é json").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(relatorio_demo(), relatorio_demo());
    assert!(relatorio_demo().contains("Terreno"));
    assert!(demo_json().contains("\"agente\":\"ara123\""));
    let svg = gerar_grafico();
    assert_eq!(svg, gerar_grafico());
    let em_disco = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"),
    )
    .unwrap();
    assert_eq!(svg, em_disco);
}

#[test]
fn pagina_tem_sliders_e_forma() {
    let html = pagina_html();
    assert!(html.contains("Geometria"));
    assert!(html.contains("id=\"lados\""));
    assert!(html.contains("id=\"forma\""));
    assert_eq!(PORTA_PADRAO, 1230);
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || servir_em(ouvinte));

    let saude = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(saude.contains("200 OK"), "{saude}");
    assert!(saude.contains("\"agente\":\"ara123\""));
    assert!(saude.contains("\"porta\":1230"));

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"ok\":true"));

    let corpo = r#"{"forma":"poligono","lados":6,"lado":4}"#;
    let post = pedir(
        porta,
        &format!(
            "POST /api/calcular HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("41.5692"), "{post}");

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Geometria"));
    let nada = pedir(porta, "GET /nada HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(nada.contains("404"));
}

#[test]
fn cli_demo_e_calcular_exemplo() {
    let bin = env!("CARGO_BIN_EXE_ara123");
    let versao = Command::new(bin).arg("--version").output().unwrap();
    assert!(String::from_utf8_lossy(&versao.stdout).contains("ara123 1.0.0"));
    let demo = Command::new(bin).arg("demo").output().unwrap();
    assert!(demo.status.success());
    assert!(String::from_utf8_lossy(&demo.stdout).contains("Pizza"));
    let exemplo = Command::new(bin)
        .args(["calcular", "exemplo/forma.json"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(exemplo.status.success());
    assert!(String::from_utf8_lossy(&exemplo.stdout).contains("hexágono"));
    let desconhecido = Command::new(bin).arg("explodir").output().unwrap();
    assert!(!desconhecido.status.success());
}

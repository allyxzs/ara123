//! CLI do ARA 123 Geometria Viva.
//!   bin/ara123 demo [--json]
//!   bin/ara123 calcular exemplo/forma.json [--json]
//!   bin/ara123 poligono 6 4 · circulo 15 · triangulo 3 4 5
//!   bin/ara123 grafico [arquivo.svg]
//!   bin/ara123 serve [--porta 1230]

use std::process::ExitCode;

use ara123::demo::{demo_json, relatorio_demo};
use ara123::grafico::gerar_grafico;
use ara123::json::parse_objeto;
use ara123::nucleo::{
    calcular, circulo, fmt, medida_json, pitagoras, poligono_regular, retangulo,
    trapezio, triangulo_lados, Medida, PORTA_PADRAO, VERSAO,
};
use ara123::servidor::servir;

fn ajuda() -> String {
    format!(
        "ARA 123 · Geometria Viva {VERSAO}\n\
         Formas que você pode puxar pelos vértices.\n\n\
         Área, perímetro, ângulos internos, apótema, Heron e Pitágoras —\n\
         com a leitura em português de cada resultado e a moral da mesma\n\
         volta: quanto mais redonda a forma, mais área ela abraça.\n\
         Tudo local e privado, sem crates externas.\n\n\
         Uso:\n\
         \x20 ./bin/ara123 demo                       demonstração offline (formas do cotidiano)\n\
         \x20 ./bin/ara123 demo --json                a mesma demo em JSON\n\
         \x20 ./bin/ara123 calcular exemplo/forma.json\n\
         \x20 ./bin/ara123 poligono 6 4               hexágono de lado 4\n\
         \x20 ./bin/ara123 circulo 15                 círculo de raio 15\n\
         \x20 ./bin/ara123 retangulo 12 8\n\
         \x20 ./bin/ara123 triangulo 3 4 5\n\
         \x20 ./bin/ara123 trapezio 10 6 4\n\
         \x20 ./bin/ara123 pitagoras 3 4\n\
         \x20 ./bin/ara123 grafico                    imprime assets/grafico.svg\n\
         \x20 ./bin/ara123 grafico arq.svg            grava o gráfico em arq.svg\n\
         \x20 ./bin/ara123 serve                      laboratório em http://127.0.0.1:{PORTA_PADRAO}/\n\
         \x20 ./bin/ara123 --version                  versão\n\
         \x20 ./bin/ara123 help                       esta ajuda\n\n\
         O arquivo de exemplo é JSON plano: {{\"forma\":\"poligono\",\"lados\":6,\"lado\":4}}.\n"
    )
}

fn numero(args: &[String], indice: usize, nome: &str) -> Result<f64, String> {
    args.get(indice)
        .ok_or_else(|| format!("faltou o valor de {nome}"))?
        .replace(',', ".")
        .parse::<f64>()
        .map_err(|_| format!("{nome} precisa ser um número"))
}

fn imprimir(medida: &Medida, json: bool) {
    if json {
        println!("{{\"ok\":true,\"medida\":{}}}", medida_json(medida));
        return;
    }
    println!("{}", medida.forma);
    println!(
        "área {} · perímetro {}",
        fmt(medida.area),
        fmt(medida.perimetro)
    );
    for (chave, valor) in &medida.detalhes {
        println!("{chave}: {valor}");
    }
    println!("{}", medida.leitura);
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    let resto = &args[args.len().min(1)..];
    let json = resto.iter().any(|a| a == "--json");
    let posicionais: Vec<&String> = resto.iter().filter(|a| !a.starts_with("--")).collect();
    match comando {
        "help" | "--help" | "-h" => {
            print!("{}", ajuda());
            Ok(())
        }
        "--version" | "-v" | "version" => {
            println!("ara123 {VERSAO}");
            Ok(())
        }
        "demo" => {
            if json {
                println!("{{\"ok\":true,\"demo\":{}}}", demo_json());
            } else {
                print!("{}", relatorio_demo());
            }
            Ok(())
        }
        "grafico" => {
            let svg = gerar_grafico();
            match posicionais.first() {
                Some(destino) => std::fs::write(destino, svg)
                    .map_err(|e| format!("não consegui gravar {destino}: {e}")),
                None => {
                    print!("{svg}");
                    Ok(())
                }
            }
        }
        "serve" => {
            let mut porta = PORTA_PADRAO;
            if let Some(pos) = resto.iter().position(|a| a == "--porta") {
                porta = resto
                    .get(pos + 1)
                    .and_then(|v| v.parse::<u16>().ok())
                    .filter(|p| *p >= 1)
                    .ok_or("porta inválida")?;
            }
            servir(porta)
        }
        "calcular" => {
            let arquivo = posicionais
                .first()
                .ok_or("uso: calcular <forma.json>")?;
            let conteudo = std::fs::read_to_string(arquivo)
                .map_err(|_| format!("não consegui ler {arquivo}"))?;
            let campos = parse_objeto(&conteudo)?;
            let medida = calcular(&campos)?;
            imprimir(&medida, json);
            Ok(())
        }
        "poligono" | "polígono" => {
            let lados = numero(resto, 0, "lados")?.round() as u32;
            imprimir(&poligono_regular(lados, numero(resto, 1, "lado")?)?, json);
            Ok(())
        }
        "circulo" | "círculo" => {
            imprimir(&circulo(numero(resto, 0, "raio")?)?, json);
            Ok(())
        }
        "retangulo" | "retângulo" => {
            imprimir(
                &retangulo(numero(resto, 0, "base")?, numero(resto, 1, "altura")?)?,
                json,
            );
            Ok(())
        }
        "triangulo" | "triângulo" => {
            imprimir(
                &triangulo_lados(
                    numero(resto, 0, "lado a")?,
                    numero(resto, 1, "lado b")?,
                    numero(resto, 2, "lado c")?,
                )?,
                json,
            );
            Ok(())
        }
        "trapezio" | "trapézio" => {
            imprimir(
                &trapezio(
                    numero(resto, 0, "base maior")?,
                    numero(resto, 1, "base menor")?,
                    numero(resto, 2, "altura")?,
                )?,
                json,
            );
            Ok(())
        }
        "pitagoras" | "pitágoras" => {
            imprimir(
                &pitagoras(numero(resto, 0, "cateto 1")?, numero(resto, 1, "cateto 2")?)?,
                json,
            );
            Ok(())
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{}", ajuda())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("erro: {mensagem}");
            ExitCode::FAILURE
        }
    }
}

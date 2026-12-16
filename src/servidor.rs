//! Servidor HTTP local do ARA 123, só em 127.0.0.1:1230 (std::net).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use crate::demo::demo_json;
use crate::json::parse_objeto;
use crate::nucleo::{calcular, medida_json, PORTA_PADRAO, VERSAO};
use crate::web::pagina_html;

const LIMITE_CORPO: usize = 1024 * 1024;

fn responder(fluxo: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        404 => "404 Not Found",
        405 => "405 Method Not Allowed",
        _ => "500 Internal Server Error",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn responder_json(fluxo: &mut TcpStream, codigo: u16, corpo: &str) {
    responder(fluxo, codigo, "application/json; charset=utf-8", corpo);
}

fn erro_json(fluxo: &mut TcpStream, codigo: u16, mensagem: &str) {
    responder_json(
        fluxo,
        codigo,
        &format!(
            "{{\"ok\":false,\"erro\":{}}}",
            crate::json::texto(mensagem)
        ),
    );
}

fn atender(mut fluxo: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 8192];
    // lê até o fim dos cabeçalhos e depois o corpo pelo Content-Length
    let mut cabecalho_fim = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = buffer
                        .windows(4)
                        .position(|janela| janela == b"\r\n\r\n")
                    {
                        cabecalho_fim = Some(pos + 4);
                        let cabecalho = String::from_utf8_lossy(&buffer[..pos]).to_lowercase();
                        for linha in cabecalho.lines() {
                            if let Some(valor) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = valor.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    if buffer.len() >= fim + tamanho_corpo.min(LIMITE_CORPO) {
                        break;
                    }
                }
                if buffer.len() > LIMITE_CORPO + 65536 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let primeira = cabecalho.lines().next().unwrap_or("");
    let mut tokens = primeira.split_whitespace();
    let metodo = tokens.next().unwrap_or("");
    let caminho = tokens.next().unwrap_or("/").split('?').next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(
            &mut fluxo,
            200,
            "text/html; charset=utf-8",
            &pagina_html(),
        ),
        ("GET", "/api/health") => responder_json(
            &mut fluxo,
            200,
            &format!(
                "{{\"ok\":true,\"agente\":\"ara123\",\"nome\":\"Geometria Viva\",\
                 \"versao\":\"{VERSAO}\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => {
            responder_json(&mut fluxo, 200, &format!("{{\"ok\":true,\"demo\":{}}}", demo_json()))
        }
        ("POST", "/api/calcular") => {
            if corpo.len() > LIMITE_CORPO {
                erro_json(&mut fluxo, 400, "corpo da requisição grande demais");
                return;
            }
            match parse_objeto(corpo).and_then(|campos| calcular(&campos)) {
                Ok(medida) => responder_json(
                    &mut fluxo,
                    200,
                    &format!("{{\"ok\":true,\"medida\":{}}}", medida_json(&medida)),
                ),
                Err(mensagem) => erro_json(&mut fluxo, 400, &mensagem),
            }
        }
        (_, "/api/calcular") => erro_json(&mut fluxo, 405, "use POST"),
        _ => erro_json(&mut fluxo, 404, "rota não encontrada"),
    }
}

pub fn servir_em(ouvinte: TcpListener) {
    for fluxo in ouvinte.incoming() {
        match fluxo {
            Ok(fluxo) => {
                thread::spawn(move || atender(fluxo));
            }
            Err(_) => break,
        }
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 123 Geometria Viva em http://127.0.0.1:{porta}/ (só local)");
    servir_em(ouvinte);
    Ok(())
}

//! JSON mínimo (só stdlib): objetos planos de string/bool/número e escape.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Bool(bool),
    Numero(f64),
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Analisa um objeto JSON plano: {"k":"v","n":1,"b":true}. Erro descritivo.
pub fn parse_objeto(entrada: &str) -> Result<BTreeMap<String, Valor>, String> {
    let chars: Vec<char> = entrada.trim().chars().collect();
    let mut i = 0usize;
    fn pular(chars: &[char], i: &mut usize) {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
    }
    fn ler_texto(chars: &[char], i: &mut usize) -> Result<String, String> {
        if *i >= chars.len() || chars[*i] != '"' {
            return Err("esperava texto entre aspas".into());
        }
        *i += 1;
        let mut out = String::new();
        while *i < chars.len() {
            match chars[*i] {
                '"' => {
                    *i += 1;
                    return Ok(out);
                }
                '\\' => {
                    *i += 1;
                    if *i >= chars.len() {
                        break;
                    }
                    match chars[*i] {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        outro => out.push(outro),
                    }
                    *i += 1;
                }
                c => {
                    out.push(c);
                    *i += 1;
                }
            }
        }
        Err("texto sem fechamento".into())
    }

    pular(&chars, &mut i);
    if i >= chars.len() || chars[i] != '{' {
        return Err("esperava um objeto JSON { ... }".into());
    }
    i += 1;
    let mut mapa = BTreeMap::new();
    pular(&chars, &mut i);
    if i < chars.len() && chars[i] == '}' {
        return Ok(mapa);
    }
    loop {
        pular(&chars, &mut i);
        let chave = ler_texto(&chars, &mut i)?;
        pular(&chars, &mut i);
        if i >= chars.len() || chars[i] != ':' {
            return Err("esperava ':' depois da chave".into());
        }
        i += 1;
        pular(&chars, &mut i);
        if i >= chars.len() {
            return Err("valor faltando".into());
        }
        let valor = match chars[i] {
            '"' => Valor::Texto(ler_texto(&chars, &mut i)?),
            't' | 'f' => {
                let resto: String = chars[i..].iter().collect();
                if resto.starts_with("true") {
                    i += 4;
                    Valor::Bool(true)
                } else if resto.starts_with("false") {
                    i += 5;
                    Valor::Bool(false)
                } else {
                    return Err("valor booleano inválido".into());
                }
            }
            _ => {
                let inicio = i;
                while i < chars.len()
                    && (chars[i].is_ascii_digit() || "-+.eE".contains(chars[i]))
                {
                    i += 1;
                }
                let bruto: String = chars[inicio..i].iter().collect();
                bruto
                    .parse::<f64>()
                    .map(Valor::Numero)
                    .map_err(|_| format!("número inválido: {bruto}"))?
            }
        };
        mapa.insert(chave, valor);
        pular(&chars, &mut i);
        match chars.get(i) {
            Some(',') => i += 1,
            Some('}') => return Ok(mapa),
            _ => return Err("esperava ',' ou '}'".into()),
        }
    }
}

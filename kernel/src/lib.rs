// SPDX-License-Identifier: AGPL-3.0-only
//! Portable, bounded notebook execution. This crate has no external Cargo dependencies.
#[path = "../../src-web/engine/rational.rs"]
pub mod rational;
#[path = "../../src-web/engine/symbolic.rs"]
pub mod symbolic;
#[path = "../../src-web/engine/chemistry.rs"]
pub mod chemistry;

mod algebra;
mod research;
mod science;
#[cfg(target_arch = "wasm32")]
mod wasm;

use rational::BigRational;
use std::{collections::BTreeMap, fmt::Write};
use symbolic::{Expr, Parser};

pub const MAX_BYTES: usize = 8192;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
type Bindings = BTreeMap<String, BigRational>;

#[derive(Debug)]
pub struct Answer {
    pub kind: &'static str,
    pub value: String,
    pub points: Vec<(String, String)>,
    pub certificate: Option<[String; 4]>,
}

impl Answer {
    fn new(kind: &'static str, value: impl Into<String>) -> Self {
        Self { kind, value: value.into(), points: Vec::new(), certificate: None }
    }
}

#[derive(Default)]
pub struct Notebook { bindings: Bindings }

pub struct Entry { pub input: String, pub answer: Answer }

#[derive(Debug)]
pub struct Failure { pub line: usize, pub message: String }

impl Notebook {
    pub fn run(&mut self, source: &str) -> Result<Vec<Entry>, Failure> {
        let fail = |line, message: &str| Failure { line, message: message.into() };
        if source.len() > MAX_BYTES { return Err(fail(1, "Notebook exceeds 8192 UTF-8 bytes.")); }
        let mut bindings = self.bindings.clone();
        let mut entries = Vec::new();
        for (line, raw) in source.lines().enumerate() {
            for statement in raw.split('#').next().unwrap_or("").split(';') {
                let input = statement.trim();
                if input.is_empty() { continue }
                if entries.len() >= 32 { return Err(fail(line + 1, "A notebook can contain up to 32 statements.")); }
                if input.len() > 512 || input.bytes().filter(|c| b"()+-*/^,[]".contains(c)).count() > 96 {
                    return Err(fail(line + 1, "Expression exceeds the length or complexity limit."));
                }
                let answer = command(input, &mut bindings).map_err(|message| Failure { line: line + 1, message })?;
                entries.push(Entry { input: input.to_owned(), answer });
            }
        }
        if entries.is_empty() { return Err(fail(1, "Enter an expression to evaluate.")); }
        self.bindings = bindings;
        Ok(entries)
    }
}

fn command(input: &str, bindings: &mut Bindings) -> Result<Answer, String> {
    let words: Vec<_> = input.split_ascii_whitespace().collect();
    match words.first().copied() {
        Some("es") => return research::command(&words[1..]),
        Some("physics") | Some("convert") | Some("chem") => return science::command(&words),
        _ => {}
    }
    let expr = Parser::parse(input)?;
    if let Expr::Equation(lhs, rhs) = &expr {
        let Expr::Variable(name) = &**lhs else { return Err("Use name = expression to bind a rational number.".into()) };
        if name.len() > 32 || (!bindings.contains_key(name) && bindings.len() >= 64) {
            return Err("Variable name or notebook binding limit exceeded.".into());
        }
        let value = algebra::number(rhs, bindings)?;
        bindings.insert(name.clone(), value.clone());
        return Ok(Answer::new("exact", value.to_string()));
    }
    algebra::evaluate(&expr, bindings)
}

fn quoted(s: &str) -> String {
    let mut text = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => text.push_str("\\\""), '\\' => text.push_str("\\\\"),
            '\n' => text.push_str("\\n"), '\r' => text.push_str("\\r"), '\t' => text.push_str("\\t"),
            c if c < ' ' => write!(text, "\\u{:04x}", c as u32).unwrap(),
            c => text.push(c),
        }
    }
    text.push('"');
    text
}

pub fn json(result: &Result<Vec<Entry>, Failure>) -> String {
    match result {
        Err(e) => format!(r#"{{"schema":1,"ok":false,"line":{},"message":{}}}"#, e.line, quoted(&e.message)),
        Ok(entries) => {
            let mut out = String::from(r#"{"schema":1,"ok":true,"cells":["#);
            for (i, entry) in entries.iter().enumerate() {
                if i > 0 { out.push(','); }
                let a = &entry.answer;
                write!(out, r#"{{"input":{},"kind":{},"value":{}"#, quoted(&entry.input), quoted(a.kind), quoted(&a.value)).unwrap();
                if let Some([n,x,y,z]) = &a.certificate {
                    write!(out, r#","certificate":{{"n":{},"x":{},"y":{},"z":{}}}"#, quoted(n),quoted(x),quoted(y),quoted(z)).unwrap();
                }
                if !a.points.is_empty() {
                    out.push_str(r#","points":["#);
                    for (i, (x,y)) in a.points.iter().enumerate() {
                        if i>0 { out.push(','); }
                        write!(out,"[{},{}]",quoted(x),quoted(y)).unwrap();
                    }
                    out.push(']');
                }
                out.push('}');
            }
            out.push_str("]}"); out
        }
    }
}

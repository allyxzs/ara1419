//! Minimal JSON parser/serializer (stdlib only, no external crates).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        if let Json::Obj(m) = self { m.get(key) } else { None }
    }
    pub fn as_f64(&self) -> Option<f64> { if let Json::Num(n) = self { Some(*n) } else { None } }
    pub fn as_str(&self) -> Option<&str> { if let Json::Str(s) = self { Some(s) } else { None } }
    pub fn dump(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", *n as i64) }
                else { format!("{:.4}", n).trim_end_matches('0').trim_end_matches('.').to_string() }
            }
            Json::Str(s) => format!("\"{}\"", escape(s)),
            Json::Arr(a) => format!("[{}]", a.iter().map(|v| v.dump()).collect::<Vec<_>>().join(",")),
            Json::Obj(m) => format!("{{{}}}", m.iter()
                .map(|(k, v)| format!("\"{}\":{}", escape(k), v.dump()))
                .collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn parse(text: &str) -> Result<Json, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut p = Parser { chars, pos: 0 };
    let v = p.value()?;
    p.ws();
    if p.pos != p.chars.len() { return Err("trailing characters".into()); }
    Ok(v)
}

struct Parser { chars: Vec<char>, pos: usize }
impl Parser {
    fn ws(&mut self) { while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() { self.pos += 1; } }
    fn peek(&mut self) -> Result<char, String> {
        self.ws(); self.chars.get(self.pos).copied().ok_or_else(|| "unexpected end".to_string())
    }
    fn value(&mut self) -> Result<Json, String> {
        match self.peek()? {
            '{' => { self.pos += 1; let mut m = BTreeMap::new();
                if self.peek()? == '}' { self.pos += 1; return Ok(Json::Obj(m)); }
                loop {
                    let key = match self.value()? { Json::Str(s) => s, _ => return Err("object key must be string".into()) };
                    if self.peek()? != ':' { return Err("expected :".into()); }
                    self.pos += 1;
                    let val = self.value()?;
                    m.insert(key, val);
                    match self.peek()? { ',' => { self.pos += 1; } '}' => { self.pos += 1; break; }
                        c => return Err(format!("expected , or }} got {}", c)) }
                }
                Ok(Json::Obj(m)) }
            '[' => { self.pos += 1; let mut a = Vec::new();
                if self.peek()? == ']' { self.pos += 1; return Ok(Json::Arr(a)); }
                loop {
                    a.push(self.value()?);
                    match self.peek()? { ',' => { self.pos += 1; } ']' => { self.pos += 1; break; }
                        c => return Err(format!("expected , or ] got {}", c)) }
                }
                Ok(Json::Arr(a)) }
            '"' => Ok(Json::Str(self.string()?)),
            't' => self.lit("true", Json::Bool(true)),
            'f' => self.lit("false", Json::Bool(false)),
            'n' => self.lit("null", Json::Null),
            _ => self.number(),
        }
    }
    fn lit(&mut self, word: &str, val: Json) -> Result<Json, String> {
        for c in word.chars() {
            if self.chars.get(self.pos) != Some(&c) { return Err("bad literal".into()); }
            self.pos += 1;
        }
        Ok(val)
    }
    fn string(&mut self) -> Result<String, String> {
        self.pos += 1; let mut out = String::new();
        loop {
            let c = *self.chars.get(self.pos).ok_or("unterminated string")?;
            self.pos += 1;
            match c {
                '"' => break,
                '\\' => {
                    let e = *self.chars.get(self.pos).ok_or("bad escape")?; self.pos += 1;
                    match e {
                        '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                        'n' => out.push('\n'), 'r' => out.push('\r'), 't' => out.push('\t'),
                        'b' => out.push('\u{8}'), 'f' => out.push('\u{c}'),
                        'u' => {
                            let hex: String = self.chars[self.pos..self.pos + 4].iter().collect();
                            self.pos += 4;
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u")?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("bad escape".into()),
                    }
                }
                c => out.push(c),
            }
        }
        Ok(out)
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], '-' | '+' | '.' | 'e' | 'E' | '0'..='9') { self.pos += 1; }
        let s: String = self.chars[start..self.pos].iter().collect();
        s.parse::<f64>().map(Json::Num).map_err(|_| format!("bad number {}", s))
    }
}

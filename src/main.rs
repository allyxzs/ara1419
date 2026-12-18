//! ARA 1419 Near-Earth Asteroid Tracker — CLI + local server (127.0.0.1 only).
use ara1419::core::{demo, grafico_svg, track};
use ara1419::json::{parse, Json};
use ara1419::web::PAGE;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 14190;

fn items_from(data: &Json) -> Result<Vec<Json>, String> {
    if let Some(Json::Arr(a)) = data.get("items") { return Ok(a.clone()); }
    if let Json::Arr(a) = data { return Ok(a.clone()); }
    Ok(vec![data.clone()])
}

fn print_table(data: &Json, lang: &str) {
    let (title, tracked, closest, largest) = match lang {
        "pt" => ("Near-Earth Asteroid Tracker", "aproximações", "mais próxima", "maior"),
        "es" => ("Near-Earth Asteroid Tracker", "aproximaciones", "más cercana", "mayor"),
        _ => ("Near-Earth Asteroid Tracker", "approaches", "closest", "largest"),
    };
    println!("ARA 1419 — {} (demo, 2026-12-18)", title);
    if let Some(Json::Arr(rows)) = data.get("rows") {
        for r in rows {
            println!("- {:<24} {}  {:>7.3} LD  {:>5.1} km/s  {:>9.3} Mt  {}",
                r.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                r.get("date").and_then(|v| v.as_str()).unwrap_or(""),
                r.get("lunar_distances").and_then(|v| v.as_f64()).unwrap_or(0.0),
                r.get("velocity_kms").and_then(|v| v.as_f64()).unwrap_or(0.0),
                r.get("energy_mt").and_then(|v| v.as_f64()).unwrap_or(0.0),
                r.get("verdict").and_then(|v| v.as_str()).unwrap_or(""));
        }
    }
    if let Some(s) = data.get("summary") {
        println!("{:.0} {} · {} {:.3} LD · {} {:.0} m",
            s.get("count").and_then(|v| v.as_f64()).unwrap_or(0.0), tracked,
            closest, s.get("closest_ld").and_then(|v| v.as_f64()).unwrap_or(0.0),
            largest, s.get("largest_m").and_then(|v| v.as_f64()).unwrap_or(0.0));
    }
}

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => {
            let mut m = BTreeMap::new();
            m.insert("ok".into(), Json::Bool(true));
            m.insert("agente".into(), Json::Str("ara1419".into()));
            m.insert("porta".into(), Json::Num(PORT as f64));
            (200, "application/json", Json::Obj(m).dump())
        }
        ("GET", "/api/demo") => (200, "application/json", demo().dump()),
        ("POST", "/api/track") => {
            let result = parse(body).and_then(|d| items_from(&d)).and_then(|items| track(&items));
            match result {
                Ok(v) => (200, "application/json", v.dump()),
                Err(e) => (400, "application/json",
                    format!("{{\"error\":\"{}\"}}", ara1419::json::escape(&e))),
            }
        }
        _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
    }
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1419 Near-Earth Asteroid Tracker at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 65536];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let mut parts = req.splitn(2, "\r\n\r\n");
                let head = parts.next().unwrap_or("");
                let body = parts.next().unwrap_or("");
                let mut line = head.split_whitespace();
                let method = line.next().unwrap_or("GET");
                let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
                let (status, ctype, payload) = handle(method, path, body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    status, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() { lang = raw[i + 1].clone(); i += 2; }
        else { args.push(raw[i].clone()); i += 1; }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "--version" => println!("ara1419 1.0.0"),
        "demo" => print_table(&demo(), &lang),
        "track" => {
            let path = args.get(1).expect("usage: ara1419 track <file.json>");
            let text = std::fs::read_to_string(path).expect("read input file");
            let data = parse(&text).expect("parse JSON");
            let items = items_from(&data).expect("items");
            print_table(&track(&items).expect("track"), &lang);
        }
        "grafico" => {
            let svg = grafico_svg();
            if let Some(path) = args.get(1) {
                std::fs::write(path, svg).expect("write grafico");
            } else { print!("{}", svg); }
        }
        "serve" => serve(),
        _ => println!("usage: ara1419 demo|track <file.json>|grafico [path]|serve|--version [--lang en|pt|es]"),
    }
}

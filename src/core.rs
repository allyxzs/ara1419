//! ARA 1419 Near-Earth Asteroid Tracker — core math.
use crate::json::Json;
use std::collections::BTreeMap;

pub const LUNAR_KM: f64 = 384_400.0;
pub const AU_KM: f64 = 149_597_870.7;
pub const DENSITY: f64 = 3_000.0; // kg/m^3, rocky body assumption
pub const MT_JOULES: f64 = 4.184e15;

pub fn lunar_distances(distance_km: f64) -> f64 { distance_km / LUNAR_KM }

pub fn energy_megatons(diameter_m: f64, velocity_kms: f64) -> f64 {
    let radius = diameter_m / 2.0;
    let mass = DENSITY * 4.0 / 3.0 * std::f64::consts::PI * radius.powi(3);
    let v = velocity_kms * 1_000.0;
    0.5 * mass * v * v / MT_JOULES
}

pub fn watch_level(lunar: f64, diameter_m: f64) -> &'static str {
    if lunar < 1.0 || (lunar < 5.0 && diameter_m >= 140.0) { "close" }
    else if lunar < 10.0 { "watch" } else { "routine" }
}

fn num(item: &Json, key: &str) -> Result<f64, String> {
    item.get(key).and_then(|v| v.as_f64())
        .ok_or_else(|| format!("field {} must be a number", key))
}

fn round(v: f64, places: i32) -> f64 {
    let f = 10f64.powi(places); (v * f).round() / f
}

pub fn track_one(item: &Json) -> Result<Json, String> {
    let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("Unnamed asteroid").to_string();
    let date = item.get("date").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let distance = num(item, "distance_km")?;
    let velocity = num(item, "velocity_kms")?;
    let diameter = num(item, "diameter_m")?;
    if distance <= 0.0 || velocity <= 0.0 || diameter <= 0.0 {
        return Err("distance_km, velocity_kms and diameter_m must be positive".into());
    }
    let lunar = lunar_distances(distance);
    let mut row = BTreeMap::new();
    row.insert("name".into(), Json::Str(name));
    row.insert("date".into(), Json::Str(date));
    row.insert("distance_km".into(), Json::Num(round(distance, 0)));
    row.insert("lunar_distances".into(), Json::Num(round(lunar, 3)));
    row.insert("au".into(), Json::Num(round(distance / AU_KM, 5)));
    row.insert("velocity_kms".into(), Json::Num(velocity));
    row.insert("diameter_m".into(), Json::Num(diameter));
    row.insert("energy_mt".into(), Json::Num(round(energy_megatons(diameter, velocity), 3)));
    row.insert("verdict".into(), Json::Str(watch_level(lunar, diameter).into()));
    row.insert("hero".into(), Json::Num(round(lunar, 3)));
    Ok(Json::Obj(row))
}

pub fn track(items: &[Json]) -> Result<Json, String> {
    if items.is_empty() { return Err("items must be a non-empty list".into()); }
    let mut rows: Vec<Json> = items.iter().map(track_one).collect::<Result<_, _>>()?;
    rows.sort_by(|a, b| {
        let da = a.get("date").and_then(|v| v.as_str()).unwrap_or("");
        let db = b.get("date").and_then(|v| v.as_str()).unwrap_or("");
        da.cmp(db)
    });
    let closest = rows.iter().filter_map(|r| r.get("lunar_distances").and_then(|v| v.as_f64()))
        .fold(f64::INFINITY, f64::min);
    let largest = rows.iter().filter_map(|r| r.get("diameter_m").and_then(|v| v.as_f64()))
        .fold(0.0, f64::max);
    let mut summary = BTreeMap::new();
    summary.insert("count".into(), Json::Num(rows.len() as f64));
    summary.insert("closest_ld".into(), Json::Num(closest));
    summary.insert("largest_m".into(), Json::Num(largest));
    let mut out = BTreeMap::new();
    out.insert("rows".into(), Json::Arr(rows));
    out.insert("summary".into(), Json::Obj(summary));
    Ok(Json::Obj(out))
}

pub fn demo_items() -> Vec<Json> {
    crate::json::parse(r#"[
      {"name":"2026 XA1 (fictional)","date":"2026-12-24","distance_km":238000,"velocity_kms":12.5,"diameter_m":45},
      {"name":"2026 YB7 (fictional)","date":"2027-01-03","distance_km":922560,"velocity_kms":18.2,"diameter_m":120},
      {"name":"2027 AC3 (fictional)","date":"2027-01-19","distance_km":3421160,"velocity_kms":9.8,"diameter_m":310},
      {"name":"2026 ZK2 (fictional)","date":"2026-12-30","distance_km":7111400,"velocity_kms":22.4,"diameter_m":18}
    ]"#).map(|v| if let Json::Arr(a) = v { a } else { vec![] }).unwrap_or_default()
}

pub fn demo() -> Json { track(&demo_items()).expect("demo data is valid") }

pub fn grafico_svg() -> String {
    let data = demo();
    let rows = if let Some(Json::Arr(a)) = data.get("rows") { a.clone() } else { vec![] };
    let max = rows.iter().filter_map(|r| r.get("lunar_distances").and_then(|v| v.as_f64()))
        .fold(0.0, f64::max).max(1.0);
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\">\n\
        <rect width=\"760\" height=\"420\" fill=\"#0a1626\"/>\n\
        <text x=\"30\" y=\"40\" font-family=\"sans-serif\" font-size=\"20\" fill=\"#eef6ff\">\
        ARA 1419 — close approaches (lunar distances)</text>\n");
    for (i, r) in rows.iter().enumerate() {
        let y = 80 + i * 80;
        let ld = r.get("lunar_distances").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let name = r.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let w = 430.0 * (1.0 + ld).log10() / (1.0 + max).log10();
        s.push_str(&format!("<text x=\"30\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#b9d2e8\">{}</text>\n", y + 22, name));
        s.push_str(&format!("<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"8\" fill=\"#fca5a5\"/>\n", y, w));
        s.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#eef6ff\">{:.2} LD</text>\n", 262.0 + w, y + 22, ld));
    }
    s.push_str("</svg>\n");
    s
}

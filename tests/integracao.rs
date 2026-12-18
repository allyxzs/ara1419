use ara1419::core::{demo, energy_megatons, grafico_svg, lunar_distances, track, watch_level};
use ara1419::json::{parse, Json};
use ara1419::web::PAGE;

#[test]
fn lunar_distance_conversion() {
    assert!((lunar_distances(384_400.0) - 1.0).abs() < 1e-9);
    assert!((lunar_distances(768_800.0) - 2.0).abs() < 1e-9);
}

#[test]
fn energy_scales_with_cube_of_diameter() {
    let small = energy_megatons(50.0, 15.0);
    let big = energy_megatons(100.0, 15.0);
    assert!((big / small - 8.0).abs() < 0.01);
    assert!(energy_megatons(50.0, 30.0) > energy_megatons(50.0, 15.0));
}

#[test]
fn watch_levels() {
    assert_eq!(watch_level(0.6, 45.0), "close");
    assert_eq!(watch_level(3.0, 200.0), "close");
    assert_eq!(watch_level(8.9, 310.0), "watch");
    assert_eq!(watch_level(18.5, 18.0), "routine");
}

#[test]
fn demo_sorted_by_date_with_summary() {
    let d = demo();
    let rows = match d.get("rows") { Some(Json::Arr(a)) => a.clone(), _ => panic!("rows") };
    assert_eq!(rows.len(), 4);
    let dates: Vec<&str> = rows.iter()
        .map(|r| r.get("date").and_then(|v| v.as_str()).unwrap()).collect();
    let mut sorted = dates.clone(); sorted.sort();
    assert_eq!(dates, sorted);
    let s = d.get("summary").unwrap();
    assert_eq!(s.get("count").and_then(|v| v.as_f64()), Some(4.0));
    assert!(s.get("closest_ld").and_then(|v| v.as_f64()).unwrap() < 1.0);
}

#[test]
fn track_rejects_bad_input() {
    assert!(track(&[]).is_err());
    let bad = parse(r#"{"name":"x","distance_km":-5,"velocity_kms":10,"diameter_m":10}"#).unwrap();
    assert!(track(&[bad]).is_err());
}

#[test]
fn json_parser_roundtrip() {
    let v = parse(r#"{"a":[1,2.5,"três"],"b":true,"c":null}"#).unwrap();
    let dumped = v.dump();
    assert_eq!(parse(&dumped).unwrap(), v);
    assert!(parse("{oops").is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 1419"));
}

#[test]
fn trilingual_page() {
    // Extract the I18N JSON object and compare key sets across languages.
    let start = PAGE.find("var I18N=").unwrap() + "var I18N=".len();
    let end = PAGE[start..].find(";\nvar FIELDS").unwrap() + start;
    let i18n = parse(&PAGE[start..end]).unwrap();
    let keys = |lang: &str| -> Vec<String> {
        match i18n.get(lang) {
            Some(Json::Obj(m)) => m.keys().cloned().collect(),
            _ => panic!("missing {}", lang),
        }
    };
    assert_eq!(keys("en"), keys("pt"));
    assert_eq!(keys("en"), keys("es"));
    assert!(PAGE.contains("data-lang=\"pt\""));
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("lang=\"en\""));
}

#[test]
fn readmes_linked() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap_or_else(|_| panic!("read {}", name));
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", name, link);
        }
    }
}

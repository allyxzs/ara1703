
use ara1703::grafico::grafico_svg;
use ara1703::nucleo::{analyze, demo_sessions, parse_input, synthetic_week, Session, DEMO_CHRONIC};
use ara1703::web::{handle, health_json, PAGE};
use std::collections::BTreeSet;

#[test] fn demo_load_math() {
    let r = analyze(&demo_sessions(), DEMO_CHRONIC);
    assert_eq!(r.daily, [420.0, 0.0, 560.0, 360.0, 0.0, 900.0, 200.0]);
    assert_eq!(r.total, 2440.0);
    assert_eq!(r.rest_days, 2);
    assert_eq!(r.hard_days, 1);
    assert!((r.acwr - 2440.0 / 2100.0).abs() < 1e-9);
    assert_eq!(r.zone, "sweet");
    assert!(r.monotony > 0.0 && r.strain > r.total);
    assert!(r.balance > 0.0 && r.balance <= 100.0);
}
#[test] fn zones_and_spike() {
    let spike: Vec<Session> = (0..7).map(|d| Session{day:d,minutes:120.0,rpe:9.0}).collect();
    let r = analyze(&spike, 2000.0);
    assert_eq!(r.zone, "risk"); assert_eq!(r.recommendation, "cut"); assert_eq!(r.rest_days, 0);
    let light = analyze(&synthetic_week(30.0, 4.0, 3), 3000.0);
    assert_eq!(light.zone, "under");
}
#[test] fn parse_example_shape() {
    let (s, c) = parse_input("{\"chronic\":1800,\"sessions\":[{\"day\":1,\"minutes\":50,\"rpe\":6}]}");
    assert_eq!(c, 1800.0); assert_eq!(s.len(), 1); assert_eq!(s[0].load(), 300.0);
}
#[test] fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1703\",\"porta\":17030}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"hero\""));
    let (code, _, body) = handle("POST", "/api/plan", "{\"chronic\":2100,\"avg_minutes\":65,\"avg_rpe\":7,\"sessions\":5}");
    assert_eq!(code, 200); assert!(body.contains("\"acwr\""));
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#f472b6"));
}
fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find("const I18N = ").unwrap();
    let seg = &PAGE[start..];
    let lstart = seg.find(&format!("\"{}\":", lang)).unwrap();
    let rest = &seg[lstart..];
    let end = [rest.find("},"), rest.find("};")].into_iter().flatten().min().unwrap_or(rest.len());
    let mut keys = BTreeSet::new();
    for part in rest[..end].split('"').collect::<Vec<_>>().windows(1) { let _ = part; }
    let toks: Vec<&str> = rest[..end].split('"').collect();
    for w in toks.windows(2) { if w[1].starts_with(':') { keys.insert(w[0].to_string()); } }
    keys.remove(lang);
    keys
}
#[test] fn trilingual_ui_and_readmes() {
    let (en, pt, es) = (i18n_keys("en"), i18n_keys("pt"), i18n_keys("es"));
    assert!(en.len() >= 20, "keys: {:?}", en);
    assert_eq!(en, pt); assert_eq!(en, es);
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
    }
}

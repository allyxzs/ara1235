use ara1235::{grafico::grafico_svg, json::parse_orders, nucleo::{board, demo}, web};
use std::collections::BTreeSet;
#[test]
fn demo_board_top_is_overdue_press() {
    let r = demo();
    assert_eq!(r.top_order, "WO-101"); assert_eq!(r.overdue, 1); assert_eq!(r.open, 5);
    assert_eq!(r.items[0].band, "urgent");
    assert!((r.preventive_ratio_pct - 50.0).abs() < 0.01);
}
#[test]
fn items_sorted_and_bands_valid() {
    let r = demo();
    for w in r.items.windows(2) { assert!(w[0].score >= w[1].score); }
    for it in &r.items { assert!(["urgent", "this_week", "planned"].contains(&it.band.as_str())); }
}
#[test]
fn parse_and_validation() {
    let orders = parse_orders(r#"{"orders":[{"id":"A","asset":"X","kind":"preventive","dueInDays":2,"downtimeHours":1,"cost":10,"criticality":3,"status":"open"}]}"#).unwrap();
    assert_eq!(board(&orders).unwrap().open, 1);
    let bad = parse_orders(r#"[{"id":"A","asset":"X","dueInDays":2,"criticality":9}]"#).unwrap();
    assert!(board(&bad).is_err());
    assert!(parse_orders("{}").is_err());
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg()); assert!(grafico_svg().contains("WO-101"));
}
#[test]
fn trilingual_dictionaries_same_keys() {
    fn keys(pairs: &'static [(&'static str, &'static str)]) -> BTreeSet<&'static str> { pairs.iter().map(|(k, _)| *k).collect() }
    assert_eq!(keys(web::EN), keys(web::PT)); assert_eq!(keys(web::EN), keys(web::ES));
    for pairs in [web::EN, web::PT, web::ES] { for (_, v) in pairs { assert!(!v.trim().is_empty()); } }
}
#[test]
fn page_and_readmes_trilingual() {
    let html = web::pagina_html();
    for l in ["en", "pt", "es"] { assert!(html.contains(&format!("data-lang=\"{l}\""))); }
    assert!(html.contains("localStorage.getItem(\"ara1235-lang\") || \"en\""));
    assert!(html.contains("localStorage.setItem(\"ara1235-lang\""));
    assert!(html.contains("<html lang=\"en\">"));
    assert!(!html.replace("http://127.0.0.1", "").contains("https://"));
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        for o in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if o != f { assert!(text[..1200.min(text.len())].contains(o), "{f} links {o}"); }
        }
        assert!(text.contains("assets/demo.gif")); assert!(text.contains("127.0.0.1:12350"));
    }
}

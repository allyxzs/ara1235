use ara1235::{grafico::grafico_svg, json::parse_orders, nucleo::{board, demo, report_json, Report}, web};
fn print_report(r: &Report, json: bool) {
    if json { println!("{}", report_json(r)); return; }
    println!("Orders: {} · open {} · overdue {} · preventive {}% · backlog downtime {}h · open cost {}",
        r.orders, r.open, r.overdue, r.preventive_ratio_pct, r.backlog_downtime_hours, r.total_cost);
    println!("Top order: {}", r.top_order);
    for it in &r.items { println!("  {}  score {}  [{}]  {} — {}", it.id, it.score, it.band, it.name, it.detail); }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let json = args.iter().any(|a| a == "--json");
    let run = |r: Result<Report, String>| match r {
        Ok(rep) => print_report(&rep, json),
        Err(e) => { eprintln!("error: {e}"); std::process::exit(1); }
    };
    match cmd {
        "--version" | "version" => println!("ara1235 1.0.0"),
        "--help" | "help" => println!("Usage: ara1235 [demo|board <file.json> [--json]|grafico [path]|serve|--version]"),
        "demo" => { println!("ARA 1235 Maintenance Manager — demo (fictional work orders) (2026-12-17)"); print_report(&demo(), json); }
        "board" => {
            let Some(path) = args.get(1) else { eprintln!("board needs a JSON file"); std::process::exit(2) };
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(1) });
            run(parse_orders(&text).and_then(|o| board(&o)));
        }
        "grafico" => match args.get(1) {
            Some(path) => std::fs::write(path, grafico_svg()).expect("write grafico"),
            None => print!("{}", grafico_svg()),
        },
        "serve" => web::serve().expect("serve"),
        other => { eprintln!("unknown command: {other}"); std::process::exit(2); }
    }
}

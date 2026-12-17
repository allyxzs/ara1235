//! ARA 1235 core: maintenance work-order board and indicators.
#[derive(Debug, Clone)]
pub struct Order { pub id: String, pub asset: String, pub kind: String, pub due_in_days: f64,
    pub downtime_hours: f64, pub cost: f64, pub criticality: f64, pub status: String }
#[derive(Debug, Clone)]
pub struct Item { pub id: String, pub name: String, pub score: f64, pub band: String, pub detail: String }
#[derive(Debug, Clone)]
pub struct Report { pub orders: usize, pub open: usize, pub overdue: usize,
    pub preventive_ratio_pct: f64, pub backlog_downtime_hours: f64, pub total_cost: f64,
    pub top_order: String, pub items: Vec<Item> }
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }
pub fn score_order(o: &Order) -> Item {
    let due_pts = if o.due_in_days <= 0.0 { 40.0 } else if o.due_in_days <= 7.0 { 32.0 - o.due_in_days * 2.0 }
        else { (18.0 - o.due_in_days / 2.0).max(0.0) };
    let score = r2((o.criticality * 10.0 + due_pts + o.downtime_hours.min(10.0)).min(100.0));
    let band = if o.due_in_days <= 0.0 || score >= 70.0 { "urgent" }
        else if o.due_in_days <= 7.0 { "this_week" } else { "planned" }.to_string();
    Item { id: o.id.clone(), name: o.asset.clone(), score, band,
        detail: format!("{} · due in {}d · downtime {}h · cost {} · criticality {}/5 · {}",
            o.kind, o.due_in_days, o.downtime_hours, o.cost, o.criticality, o.status) }
}
pub fn board(orders: &[Order]) -> Result<Report, String> {
    if orders.is_empty() { return Err("no orders".into()); }
    for o in orders {
        if !(1.0..=5.0).contains(&o.criticality) { return Err(format!("{} criticality must be 1..5", o.id)); }
        if o.downtime_hours < 0.0 || o.cost < 0.0 { return Err(format!("{} downtime/cost must be >= 0", o.id)); }
        if o.kind != "preventive" && o.kind != "corrective" { return Err(format!("{} kind must be preventive|corrective", o.id)); }
    }
    let open: Vec<&Order> = orders.iter().filter(|o| o.status != "done").collect();
    let preventive = orders.iter().filter(|o| o.kind == "preventive").count();
    let mut items: Vec<Item> = open.iter().map(|o| score_order(o)).collect();
    items.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap().then(x.id.cmp(&y.id)));
    Ok(Report { orders: orders.len(), open: open.len(),
        overdue: open.iter().filter(|o| o.due_in_days < 0.0).count(),
        preventive_ratio_pct: r2(preventive as f64 * 100.0 / orders.len() as f64),
        backlog_downtime_hours: r2(open.iter().map(|o| o.downtime_hours).sum()),
        total_cost: r2(open.iter().map(|o| o.cost).sum()),
        top_order: items.first().map(|i| i.id.clone()).unwrap_or_default(), items })
}
pub fn demo_orders() -> Vec<Order> {
    let mk = |id: &str, asset: &str, kind: &str, due: f64, down: f64, cost: f64, crit: f64, status: &str| Order {
        id: id.into(), asset: asset.into(), kind: kind.into(), due_in_days: due,
        downtime_hours: down, cost, criticality: crit, status: status.into() };
    vec![mk("WO-101","Press P2","corrective",-2.0,6.0,4200.0,5.0,"open"),
         mk("WO-102","Conveyor C1","preventive",3.0,1.0,600.0,3.0,"open"),
         mk("WO-103","Compressor A1","preventive",12.0,2.0,900.0,4.0,"open"),
         mk("WO-104","Oven F3","corrective",1.0,4.0,2600.0,4.0,"open"),
         mk("WO-105","Packer K7","preventive",20.0,0.5,350.0,2.0,"open"),
         mk("WO-106","Pump B4","corrective",6.0,3.0,1500.0,3.0,"done")]
}
pub fn demo() -> Report { board(&demo_orders()).expect("demo orders valid") }
pub fn report_json(r: &Report) -> String {
    let items: Vec<String> = r.items.iter().map(|i| format!(
        "{{\"id\":\"{}\",\"name\":\"{}\",\"score\":{},\"band\":\"{}\",\"detail\":\"{}\"}}",
        crate::json::escape(&i.id), crate::json::escape(&i.name), i.score, i.band, crate::json::escape(&i.detail))).collect();
    format!("{{\"agente\":\"ara1235\",\"summary\":{{\"orders\":{},\"open\":{},\"overdue\":{},\"preventiveRatioPct\":{},\"backlogDowntimeHours\":{},\"totalCost\":{},\"topOrder\":\"{}\"}},\"items\":[{}]}}",
        r.orders, r.open, r.overdue, r.preventive_ratio_pct, r.backlog_downtime_hours, r.total_cost, r.top_order, items.join(","))
}

//! Minimal JSON helpers (no external crates).
use crate::nucleo::Order;
pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}
/// Parse {"orders":[{...}]} or a bare array: collect leaf objects with an "id".
pub fn parse_orders(input: &str) -> Result<Vec<Order>, String> {
    let bytes: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    for start in 0..bytes.len() {
        if bytes[start] != '{' { continue; }
        let mut depth = 0i32; let mut end = None;
        for (j, c) in bytes.iter().enumerate().skip(start) {
            match c { '{' => depth += 1, '}' => { depth -= 1; if depth == 0 { end = Some(j); break; } } _ => {} }
        }
        let Some(end) = end else { continue };
        let obj: String = bytes[start..=end].iter().collect();
        if obj.matches('{').count() > 1 { continue; }
        if let Some(id) = field_str(&obj, "id") {
            out.push(Order { id,
                asset: field_str(&obj, "asset").ok_or("missing asset")?,
                kind: field_str(&obj, "kind").unwrap_or_else(|| "corrective".into()),
                due_in_days: field_num(&obj, "dueInDays").ok_or("missing dueInDays")?,
                downtime_hours: field_num(&obj, "downtimeHours").unwrap_or(0.0),
                cost: field_num(&obj, "cost").unwrap_or(0.0),
                criticality: field_num(&obj, "criticality").ok_or("missing criticality")?,
                status: field_str(&obj, "status").unwrap_or_else(|| "open".into()) });
        }
    }
    if out.is_empty() { return Err("no orders found".into()); }
    Ok(out)
}

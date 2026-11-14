use chrono::NaiveDate;

pub fn trim(s: &str) -> &str {
    s.trim()
}

pub fn money_cents(s: &str) -> Option<i64> {
    let t = s.trim().replace('$', "").replace(',', "").replace(' ', "");
    if t.is_empty() {
        return None;
    }
    if let Ok(n) = t.parse::<i64>() {
        return Some(n * 100);
    }
    let f: f64 = t.parse().ok()?;
    Some((f * 100.0).round() as i64)
}

pub fn messy_date(s: &str) -> Option<NaiveDate> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    const FMTS: &[&str] = &["%-d/%-m/%y", "%-d/%-m/%Y", "%Y-%m-%d", "%-d %b %Y", "%-d %B %Y"];
    for f in FMTS {
        if let Ok(d) = NaiveDate::parse_from_str(t, f) {
            return Some(d);
        }
    }
    None
}

pub fn normal_id(s: &str) -> String {
    let t = s.trim().to_ascii_uppercase();
    t.strip_prefix("APT-")
        .or_else(|| t.strip_prefix("JOB-"))
        .or_else(|| t.strip_prefix("CH-"))
        .unwrap_or(&t)
        .to_string()
}

pub fn normal_status(s: &str) -> &'static str {
    let t = s.trim().to_ascii_lowercase();
    match t.as_str() {
        "completed" | "complete" | "complete." => "completed",
        "dna" | "did not arrive" | "did not attend" | "no show" => "dna",
        "cancelled" | "canceled" | "cancel" => "cancelled",
        "incomplete exam" | "incomplete" | "exam incomplete" => "incomplete_exam",
        other if other.contains("incomplete") => "incomplete_exam",
        other if other.contains("dna") || other.contains("did not") => "dna",
        other if other.contains("cancel") => "cancelled",
        other if other.contains("complete") => "completed",
        _ => "other",
    }
}

pub fn fmt_nzd(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let c = cents.abs();
    format!("{sign}NZD {:.2}", c as f64 / 100.0)
}

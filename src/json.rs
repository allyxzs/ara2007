//! Minimal JSON object-of-numbers parser (standard library only).

/// Parse `{"key": number, ...}` into pairs. Returns None on malformed input.
pub fn parse_numbers(text: &str) -> Option<Vec<(String, f64)>> {
    let t = text.trim();
    if !t.starts_with('{') || !t.ends_with('}') { return None; }
    let inner = t[1..t.len() - 1].trim();
    let mut out = Vec::new();
    if inner.is_empty() { return Some(out); }
    for part in inner.split(',') {
        let (k, v) = part.split_once(':')?;
        let key = k.trim().trim_matches('"').to_string();
        if key.is_empty() { return None; }
        let value: f64 = v.trim().parse().ok()?;
        out.push((key, value));
    }
    Some(out)
}

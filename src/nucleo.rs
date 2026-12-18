//! ARA 2007 Autopilot Decision Notebook — core model. Explains how driver assistance decides: stopping distance, safety margin, time to collision and sensor horizon, with an honest capability level.
//! Level 2 means the human supervises constantly; the notebook never upgrades a system by wishful thinking.

pub const AGENT: &str = "ara2007";
pub const PORT: u16 = 20070;
pub const VERSION: &str = "1.0.0";

pub struct Field { pub key: &'static str, pub def: f64, pub lo: f64, pub hi: f64, pub unit: &'static str }
pub struct Metric { pub key: &'static str, pub label: &'static str, pub unit: &'static str, pub dec: usize, pub value: f64 }

pub const FIELDS: &[Field] = &[
    Field { key: "speed_kmh", def: 60.0, lo: 5.0, hi: 140.0, unit: "km/h" },
    Field { key: "gap_m", def: 45.0, lo: 2.0, hi: 200.0, unit: "m" },
    Field { key: "reaction_s", def: 0.8, lo: 0.1, hi: 3.0, unit: "s" },
    Field { key: "friction", def: 0.7, lo: 0.1, hi: 1.0, unit: "" },
    Field { key: "visibility_m", def: 120.0, lo: 10.0, hi: 300.0, unit: "m" },
    Field { key: "level", def: 2.0, lo: 0.0, hi: 5.0, unit: "" },
];

pub fn mn(a: f64, b: f64) -> f64 { a.min(b) }
pub fn mx(a: f64, b: f64) -> f64 { a.max(b) }
pub fn sq(x: f64) -> f64 { x.sqrt() }
pub fn tn(x: f64) -> f64 { x.tan() }
pub fn cl(x: f64, a: f64, b: f64) -> f64 { x.max(a).min(b) }
pub fn ab(x: f64) -> f64 { x.abs() }

fn get(input: &[(String, f64)], key: &str) -> f64 {
    let f = FIELDS.iter().find(|f| f.key == key).unwrap();
    let v = input.iter().find(|(k, _)| k == key).map(|(_, v)| *v).unwrap_or(f.def);
    if v.is_finite() { cl(v, f.lo, f.hi) } else { f.def }
}

/// Normalized input pairs (defaults filled, values clamped).
pub fn normalize(input: &[(String, f64)]) -> Vec<(String, f64)> {
    FIELDS.iter().map(|f| (f.key.to_string(), get(input, f.key))).collect()
}

/// Evaluate the domain model. Wet roads halve friction: try friction 0.35 and watch the margin fork close.
pub fn compute(input: &[(String, f64)]) -> Vec<Metric> {
    let speed_kmh = get(input, "speed_kmh"); let _ = speed_kmh;
    let gap_m = get(input, "gap_m"); let _ = gap_m;
    let reaction_s = get(input, "reaction_s"); let _ = reaction_s;
    let friction = get(input, "friction"); let _ = friction;
    let visibility_m = get(input, "visibility_m"); let _ = visibility_m;
    let level = get(input, "level"); let _ = level;
    vec![
        Metric { key: "stopping_m", label: "Stopping distance", unit: "m", dec: 2, value: (speed_kmh/3.6)*reaction_s+(speed_kmh/3.6)*(speed_kmh/3.6)/(2.0*friction*9.81) },
        Metric { key: "margin_m", label: "Safety margin", unit: "m", dec: 2, value: gap_m-((speed_kmh/3.6)*reaction_s+(speed_kmh/3.6)*(speed_kmh/3.6)/(2.0*friction*9.81)) },
        Metric { key: "ttc_s", label: "Time to collision", unit: "s", dec: 2, value: gap_m/mx(0.1,speed_kmh/3.6) },
        Metric { key: "horizon_s", label: "Sensor horizon", unit: "s", dec: 2, value: visibility_m/mx(0.1,speed_kmh/3.6) },
        Metric { key: "score", label: "Decision score", unit: "/100", dec: 1, value: cl(50.0+(gap_m-((speed_kmh/3.6)*reaction_s+(speed_kmh/3.6)*(speed_kmh/3.6)/(2.0*friction*9.81)))*1.4+(level-2.0)*4.0-(3.0-mn(level,3.0))*6.0,0.0,100.0) },
    ]
}

pub fn score_of(ms: &[Metric]) -> f64 {
    ms.iter().find(|m| m.key == "score").map(|m| m.value).unwrap_or(0.0)
}

pub fn verdict(score: f64) -> &'static str {
    if score >= 65.0 { "good" } else if score >= 40.0 { "mid" } else { "bad" }
}

pub fn result_json(input: &[(String, f64)]) -> String {
    let ms = compute(input);
    let norm = normalize(input);
    let inp: Vec<String> = norm.iter().map(|(k, v)| format!("\"{}\":{}", k, v)).collect();
    let mets: Vec<String> = ms.iter().map(|m| format!("\"{}\":{:.6}", m.key, m.value)).collect();
    format!("{{\"agente\":\"{}\",\"input\":{{{}}},\"metrics\":{{{}}},\"score\":{:.6},\"verdict\":\"{}\"}}",
        AGENT, inp.join(","), mets.join(","), score_of(&ms), verdict(score_of(&ms)))
}

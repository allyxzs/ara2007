//! Local-only HTTP handling: JSON API + trilingual page.
use crate::json::parse_numbers;
use crate::nucleo::{result_json, AGENT, PORT};

pub const PAGE_HTML: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2007 — Autopilot Decision Notebook</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(1000px 500px at 80% -10%,#38bdf833,transparent),#07090f;color:#e5e7eb}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{font-size:clamp(26px,4vw,44px);margin:4px 0}.tag{color:#38bdf8;font-weight:700;letter-spacing:.14em;font-size:12px}
.slogan{font-size:clamp(16px,2.4vw,22px);color:#cbd5e1;max-width:760px}.about{color:#94a3b8;max-width:820px;line-height:1.55}
.langs{display:flex;gap:6px}.langs button,.pill{background:#ffffff14;border:1px solid #ffffff2a;color:#e5e7eb;border-radius:999px;padding:8px 14px;cursor:pointer;font-weight:700}
.langs button.on{background:#38bdf8;color:#0b0f16;border-color:#38bdf8}.grid{display:grid;gap:16px;margin-top:18px}
.card{background:#ffffff0d;border:1px solid #ffffff1f;border-radius:22px;padding:18px;backdrop-filter:blur(10px);box-shadow:0 18px 50px #0008}
.hero svg{width:100%;height:auto;display:block;border-radius:16px}h2{margin:0 0 12px;font-size:18px}
.fields{display:grid;gap:12px}label{display:block;font-size:13px;color:#cbd5e1}label b{color:#fff;float:right;font-variant-numeric:tabular-nums}
input[type=range]{width:100%;accent-color:#38bdf8}.btns{display:flex;flex-wrap:wrap;gap:8px;margin-top:14px}
.pill:hover{border-color:#38bdf8}.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
.metric{background:#00000038;border:1px solid #ffffff1a;border-radius:16px;padding:14px}.metric .v{font-size:30px;font-weight:800;color:#38bdf8;font-variant-numeric:tabular-nums}
.metric .k{color:#94a3b8;font-size:13px;margin-top:4px}.verdict{margin-top:14px;padding:14px;border-radius:16px;background:#38bdf822;border:1px solid #38bdf866;font-size:18px;font-weight:700}
.notes li{margin:8px 0;color:#cbd5e1;line-height:1.5}.disc{color:#fbbf24}.foot{color:#64748b;font-size:13px;margin:20px 0;line-height:1.6}
.grid{grid-template-columns:380px 1fr}.hero{grid-column:1/-1}@media(max-width:820px){.grid{grid-template-columns:1fr!important}.hero,.inputs,.results{grid-column:1/-1!important;grid-row:auto!important}}
</style></head><body><div class="wrap">
<header><div><div class="tag">ARA 2007 · 20XX AUTONOMOUS FUTURES</div><h1>Autopilot Decision Notebook</h1><div class="slogan" data-i="slogan"></div></div>
<div class="langs"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></header>
<p class="about" data-i="about"></p>
<main class="grid">
<section class="card hero"><svg viewBox="0 0 640 240" role="img" aria-label="decision lane fork"><rect width="640" height="240" rx="18" fill="#0b1220"/><path d="M40 120 L300 120 L560 55" stroke="#38bdf8" stroke-width="34" fill="none" stroke-linecap="round" opacity=".85"/><path d="M300 120 L560 190" stroke="#f87171" stroke-width="34" fill="none" stroke-linecap="round" opacity=".55"/><path d="M40 120 L560 55" stroke="#e0f2fe" stroke-width="3" stroke-dasharray="14 12" fill="none"/><circle cx="150" cy="120" r="26" fill="#0f172a" stroke="#38bdf8" stroke-width="4"/><rect x="132" y="108" width="36" height="18" rx="6" fill="#38bdf8"/><circle cx="300" cy="120" r="12" fill="#fff"/><text x="470" y="42" fill="#bae6fd" font-size="17" font-family="monospace">BRAKE / STEER</text><text x="452" y="228" fill="#fecaca" font-size="17" font-family="monospace">OBSTACLE</text><rect x="520" y="168" width="52" height="40" rx="6" fill="#7f1d1d" stroke="#f87171"/></svg><p class="foot" data-i="live"></p></section>
<section class="card inputs"><h2 data-i="inputs"></h2><div class="fields" id="fields"></div>
<div class="btns"><button class="pill" id="b-demo" data-i="demo"></button><button class="pill" id="b-cautious" data-i="cautious"></button><button class="pill" id="b-bold" data-i="bold"></button></div></section>
<section class="card results"><h2 data-i="results"></h2><div class="metrics" id="metrics"></div><div class="verdict" id="verdict"></div></section>
<section class="card notes"><h2 data-i="notes"></h2><ul><li data-i="note1"></li><li data-i="note2"></li><li class="disc" data-i="disc"></li></ul></section>
</main><footer class="foot"><span data-i="footer"></span><br><span data-i="api"></span></footer></div>
<script>
var I18N={"en": {"inputs": "Scenario inputs", "results": "Results", "demo": "Demo scenario", "cautious": "Cautious", "bold": "Bold", "score": "Score", "good": "Comfortable margin", "mid": "Workable, watch the margins", "bad": "Risky: change the plan", "notes": "Field notes", "footer": "Local and private: runs only on 127.0.0.1, no cloud, no telemetry.", "api": "JSON API: GET /api/health · GET /api/demo · POST /api/decide", "live": "Live calculation in your browser; the same core runs in the CLI.", "slogan": "See the fork in the road before the car has to choose.", "about": "Explains how driver assistance decides: stopping distance, safety margin, time to collision and sensor horizon, with an honest capability level.", "note1": "Level 2 means the human supervises constantly; the notebook never upgrades a system by wishful thinking.", "note2": "Wet roads halve friction: try friction 0.35 and watch the margin fork close.", "disc": "Educational model only. It does not certify any vehicle or replace the manufacturer manual and traffic law.", "f_speed_kmh": "Speed", "f_gap_m": "Gap to obstacle", "f_reaction_s": "System reaction", "f_friction": "Road friction μ", "f_visibility_m": "Sensor visibility", "f_level": "Capability level (SAE)", "m_stopping_m": "Stopping distance", "m_margin_m": "Safety margin", "m_ttc_s": "Time to collision", "m_horizon_s": "Sensor horizon", "m_score": "Decision score"}, "pt": {"inputs": "Entradas do cenário", "results": "Resultados", "demo": "Cenário demo", "cautious": "Cauteloso", "bold": "Ousado", "score": "Nota", "good": "Margem confortável", "mid": "Viável, vigie as margens", "bad": "Arriscado: mude o plano", "notes": "Notas de campo", "footer": "Local e privado: roda só em 127.0.0.1, sem nuvem, sem telemetria.", "api": "API JSON: GET /api/health · GET /api/demo · POST /api/decide", "live": "Cálculo ao vivo no navegador; o mesmo núcleo roda na CLI.", "slogan": "Veja a bifurcação antes que o carro precise escolher.", "about": "Explica como a assistência ao motorista decide: distância de parada, margem de segurança, tempo até a colisão e horizonte dos sensores, com nível de capacidade honesto.", "note1": "Nível 2 significa supervisão humana constante; o caderno nunca promove um sistema por otimismo.", "note2": "Pista molhada reduz o atrito à metade: teste atrito 0,35 e veja a margem fechar.", "disc": "Modelo educacional. Não certifica nenhum veículo nem substitui o manual do fabricante e a lei de trânsito.", "f_speed_kmh": "Velocidade", "f_gap_m": "Distância ao obstáculo", "f_reaction_s": "Reação do sistema", "f_friction": "Atrito da pista μ", "f_visibility_m": "Visibilidade dos sensores", "f_level": "Nível de capacidade (SAE)", "m_stopping_m": "Distância de parada", "m_margin_m": "Margem de segurança", "m_ttc_s": "Tempo até a colisão", "m_horizon_s": "Horizonte dos sensores", "m_score": "Nota da decisão"}, "es": {"inputs": "Entradas del escenario", "results": "Resultados", "demo": "Escenario demo", "cautious": "Cauteloso", "bold": "Audaz", "score": "Nota", "good": "Margen cómodo", "mid": "Viable, vigila los márgenes", "bad": "Arriesgado: cambia el plan", "notes": "Notas de campo", "footer": "Local y privado: funciona solo en 127.0.0.1, sin nube, sin telemetría.", "api": "API JSON: GET /api/health · GET /api/demo · POST /api/decide", "live": "Cálculo en vivo en el navegador; el mismo núcleo funciona en la CLI.", "slogan": "Ve la bifurcación antes de que el coche tenga que elegir.", "about": "Explica cómo decide la asistencia al conductor: distancia de parada, margen de seguridad, tiempo hasta la colisión y horizonte de sensores, con un nivel de capacidad honesto.", "note1": "El nivel 2 significa supervisión humana constante; el cuaderno nunca asciende un sistema por optimismo.", "note2": "El asfalto mojado reduce la fricción a la mitad: prueba fricción 0,35 y mira cerrarse el margen.", "disc": "Modelo educativo. No certifica ningún vehículo ni sustituye el manual del fabricante y la ley de tráfico.", "f_speed_kmh": "Velocidad", "f_gap_m": "Distancia al obstáculo", "f_reaction_s": "Reacción del sistema", "f_friction": "Fricción del asfalto μ", "f_visibility_m": "Visibilidad de sensores", "f_level": "Nivel de capacidad (SAE)", "m_stopping_m": "Distancia de parada", "m_margin_m": "Margen de seguridad", "m_ttc_s": "Tiempo hasta la colisión", "m_horizon_s": "Horizonte de sensores", "m_score": "Nota de decisión"}};var FIELDS=[{"key": "speed_kmh", "en": "Speed", "pt": "Velocidade", "es": "Velocidad", "d": 60, "lo": 5, "hi": 140, "step": 1, "unit": "km/h"}, {"key": "gap_m", "en": "Gap to obstacle", "pt": "Dist\u00e2ncia ao obst\u00e1culo", "es": "Distancia al obst\u00e1culo", "d": 45, "lo": 2, "hi": 200, "step": 1, "unit": "m"}, {"key": "reaction_s", "en": "System reaction", "pt": "Rea\u00e7\u00e3o do sistema", "es": "Reacci\u00f3n del sistema", "d": 0.8, "lo": 0.1, "hi": 3, "step": 0.1, "unit": "s"}, {"key": "friction", "en": "Road friction \u03bc", "pt": "Atrito da pista \u03bc", "es": "Fricci\u00f3n del asfalto \u03bc", "d": 0.7, "lo": 0.1, "hi": 1, "step": 0.05, "unit": ""}, {"key": "visibility_m", "en": "Sensor visibility", "pt": "Visibilidade dos sensores", "es": "Visibilidad de sensores", "d": 120, "lo": 10, "hi": 300, "step": 5, "unit": "m"}, {"key": "level", "en": "Capability level (SAE)", "pt": "N\u00edvel de capacidade (SAE)", "es": "Nivel de capacidad (SAE)", "d": 2, "lo": 0, "hi": 5, "step": 1, "unit": ""}];var METRICS=[{key:"stopping_m",unit:"m",dec:2,f:function(v){var speed_kmh=v.speed_kmh,gap_m=v.gap_m,reaction_s=v.reaction_s,friction=v.friction,visibility_m=v.visibility_m,level=v.level=v; return (speed_kmh/3.6)*reaction_s+(speed_kmh/3.6)*(speed_kmh/3.6)/(2.0*friction*9.81);}},{key:"margin_m",unit:"m",dec:2,f:function(v){var speed_kmh=v.speed_kmh,gap_m=v.gap_m,reaction_s=v.reaction_s,friction=v.friction,visibility_m=v.visibility_m,level=v.level=v; return gap_m-((speed_kmh/3.6)*reaction_s+(speed_kmh/3.6)*(speed_kmh/3.6)/(2.0*friction*9.81));}},{key:"ttc_s",unit:"s",dec:2,f:function(v){var speed_kmh=v.speed_kmh,gap_m=v.gap_m,reaction_s=v.reaction_s,friction=v.friction,visibility_m=v.visibility_m,level=v.level=v; return gap_m/mx(0.1,speed_kmh/3.6);}},{key:"horizon_s",unit:"s",dec:2,f:function(v){var speed_kmh=v.speed_kmh,gap_m=v.gap_m,reaction_s=v.reaction_s,friction=v.friction,visibility_m=v.visibility_m,level=v.level=v; return visibility_m/mx(0.1,speed_kmh/3.6);}},{key:"score",unit:"/100",dec:1,f:function(v){var speed_kmh=v.speed_kmh,gap_m=v.gap_m,reaction_s=v.reaction_s,friction=v.friction,visibility_m=v.visibility_m,level=v.level=v; return cl(50.0+(gap_m-((speed_kmh/3.6)*reaction_s+(speed_kmh/3.6)*(speed_kmh/3.6)/(2.0*friction*9.81)))*1.4+(level-2.0)*4.0-(3.0-mn(level,3.0))*6.0,0.0,100.0);}}];
function mn(a,b){return Math.min(a,b)}function mx(a,b){return Math.max(a,b)}function sq(x){return Math.sqrt(x)}
function tn(x){return Math.tan(x)}function cl(x,a,b){return Math.max(a,Math.min(b,x))}function ab(x){return Math.abs(x)}
var lang=localStorage.getItem("ara2007-lang")||"en";if(!I18N[lang])lang="en";
var state={};FIELDS.forEach(function(f){state[f.key]=f.d});
var fieldsEl=document.getElementById("fields"),metricsEl=document.getElementById("metrics");
FIELDS.forEach(function(f){var d=document.createElement("div");d.innerHTML='<label><span data-f="'+f.key+'"></span> <b id="val-'+f.key+'"></b></label><input type="range" id="in-'+f.key+'" min="'+f.lo+'" max="'+f.hi+'" step="'+f.step+'" value="'+f.d+'">';
fieldsEl.appendChild(d);d.querySelector("input").addEventListener("input",function(e){state[f.key]=parseFloat(e.target.value);render()})});
function render(){var t=I18N[lang];document.documentElement.lang=lang==="pt"?"pt-BR":lang;
document.querySelectorAll("[data-i]").forEach(function(el){el.textContent=t[el.getAttribute("data-i")]});
document.querySelectorAll("[data-f]").forEach(function(el){el.textContent=t["f_"+el.getAttribute("data-f")]});
document.querySelectorAll(".langs button").forEach(function(b){b.className=b.getAttribute("data-lang")===lang?"on":""});
FIELDS.forEach(function(f){document.getElementById("val-"+f.key).textContent=state[f.key]+" "+f.unit;document.getElementById("in-"+f.key).value=state[f.key]});
var score=0;metricsEl.innerHTML=METRICS.map(function(m){var v=m.f(state);if(m.key==="score")score=v;
return '<div class="metric"><div class="v">'+v.toFixed(m.dec)+'</div><div class="k">'+t["m_"+m.key]+(m.unit?" ("+m.unit+")":"")+"</div></div>"}).join("");
document.getElementById("verdict").textContent=t.score+": "+score.toFixed(1)+"/100 — "+(score>=65?t.good:score>=40?t.mid:t.bad);}
document.querySelectorAll(".langs button").forEach(function(b){b.addEventListener("click",function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara2007-lang",lang);render()})});
function preset(k){FIELDS.forEach(function(f){state[f.key]=Math.max(f.lo,Math.min(f.hi,Math.round(f.d*k/f.step)*f.step))});render()}
document.getElementById("b-demo").addEventListener("click",function(){preset(1)});
document.getElementById("b-cautious").addEventListener("click",function(){preset(0.7)});
document.getElementById("b-bold").addEventListener("click",function(){preset(1.3)});
render();
</script></body></html>
"##;

/// Pure request handler, returns (status, content-type, body).
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE_HTML.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            format!("{{\"ok\":true,\"agente\":\"{}\",\"porta\":{}}}", AGENT, PORT)),
        ("GET", "/api/demo") => (200, "application/json", result_json(&[])),
        ("POST", "/api/decide") => match parse_numbers(body) {
            Some(input) => (200, "application/json", result_json(&input)),
            None => (400, "application/json", "{\"error\":\"invalid JSON\"}".to_string()),
        },
        _ => (404, "text/plain", "not found".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 2007 Autopilot Decision Notebook at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 8192];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (status, ctype, payload) = handle(method, path, body);
        let reason = if status == 200 { "OK" } else if status == 400 { "Bad Request" } else { "Not Found" };
        let _ = write!(stream, "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status, reason, ctype, payload.len(), payload);
    }
    Ok(())
}

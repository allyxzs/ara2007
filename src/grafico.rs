//! Deterministic demo chart, byte-for-byte reproducible.
use crate::nucleo::compute;

pub fn grafico_svg() -> String {
    let ms = compute(&[]);
    let maxv = ms.iter().map(|m| m.value.abs()).fold(1.0f64, f64::max);
    let h = 70 + ms.len() * 44;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" width=\"760\" height=\"{}\"><rect width=\"760\" height=\"{}\" rx=\"18\" fill=\"#0b0f16\"/><text x=\"24\" y=\"36\" fill=\"#f8fafc\" font-size=\"20\" font-family=\"sans-serif\" font-weight=\"bold\">ARA 2007 — Autopilot Decision Notebook (demo)</text>\n", h, h, h);
    for (i, m) in ms.iter().enumerate() {
        let w = ((430.0 * m.value.abs() / maxv) as i64).max(4);
        let y = 58 + i * 44;
        out += &format!("<text x=\"24\" y=\"{}\" fill=\"#cbd5e1\" font-size=\"14\" font-family=\"sans-serif\">{}</text><rect x=\"250\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"7\" fill=\"#38bdf8\"/><text x=\"{}\" y=\"{}\" fill=\"#f8fafc\" font-size=\"14\" font-family=\"monospace\">{:.dec$} {}</text>\n",
            y + 17, m.label, y, w, 258 + w, y + 17, m.value, m.unit, dec = m.dec);
    }
    out + "</svg>\n"
}

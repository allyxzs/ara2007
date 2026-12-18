use ara2007::grafico::grafico_svg;
use ara2007::nucleo::{compute, normalize, score_of, verdict, FIELDS};
use ara2007::web::{handle, PAGE_HTML};

#[test]
fn demo_score_and_verdict() {
    let ms = compute(&[]);
    assert!((score_of(&ms) - 60.0176).abs() < 0.01);
    assert_eq!(verdict(score_of(&ms)), "mid");
}
#[test]
fn clamp_and_defaults() {
    let out = normalize(&[(FIELDS[0].key.to_string(), 1e9)]);
    assert_eq!(out[0].1, FIELDS[0].hi);
    assert_eq!(out[1].1, FIELDS[1].def);
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}
#[test]
fn trilingual_page_and_readmes() {
    for key in ["inputs", "results", "demo", "cautious", "bold", "score", "good", "mid", "bad", "notes", "footer", "api", "live", "slogan", "about", "note1", "note2", "disc", "f_speed_kmh", "f_gap_m", "f_reaction_s", "f_friction", "f_visibility_m", "f_level", "m_stopping_m", "m_margin_m", "m_ttc_s", "m_horizon_s", "m_score"] {
        assert_eq!(PAGE_HTML.matches(&format!("\"{}\":", key)).count(), 3, "{}", key);
    }
    for s in ["localStorage", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE_HTML.contains(s), "{}", s);
    }
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(name).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{} {}", name, link);
        }
    }
}
#[test]
fn health_and_post_api() {
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"porta\":20070"));
    let (status, _, body) = handle("POST", "/api/decide", "{}");
    assert_eq!(status, 200);
    assert!(body.contains("\"score\""));
    let (status, _, _) = handle("POST", "/api/decide", "nope");
    assert_eq!(status, 400);
}

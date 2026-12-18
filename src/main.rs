use ara2007::grafico::grafico_svg;
use ara2007::json::parse_numbers;
use ara2007::nucleo::{compute, score_of, verdict, VERSION};
use ara2007::web::serve;

fn print_result(input: &[(String, f64)]) {
    let ms = compute(input);
    for m in &ms {
        if m.unit.is_empty() { println!("{}: {:.dec$}", m.key, m.value, dec = m.dec); }
        else { println!("{}: {:.dec$} {}", m.key, m.value, m.unit, dec = m.dec); }
    }
    println!("verdict: {}", verdict(score_of(&ms)));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara2007 {}", VERSION),
        "demo" => print_result(&[]),
        "decide" => {
            let path = match args.get(1) { Some(p) => p, None => { eprintln!("usage: ara2007 decide exemplo/cenario.json"); std::process::exit(2); } };
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1); });
            match parse_numbers(&text) {
                Some(input) => print_result(&input),
                None => { eprintln!("invalid JSON"); std::process::exit(1); }
            }
        }
        "grafico" => {
            if let Some(path) = args.get(1) {
                std::fs::write(path, grafico_svg()).unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1); });
            } else { print!("{}", grafico_svg()); }
        }
        "serve" => { if let Err(e) = serve() { eprintln!("{}", e); std::process::exit(1); } }
        _ => { eprintln!("commands: demo | decide <file.json> | grafico [path] | serve | --version"); std::process::exit(2); }
    }
}

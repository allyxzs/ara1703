
use ara1703::grafico::grafico_svg;
use ara1703::nucleo::{analyze, demo_sessions, parse_input, DEMO_CHRONIC};
use ara1703::web::serve;
use std::process::ExitCode;

fn print_report(r: &ara1703::nucleo::Report) {
    let labels = ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"];
    for (i, d) in r.daily.iter().enumerate() { println!("{} load {:>6.0} AU", labels[i], d); }
    println!("weekly load {:.0} AU | ACWR {:.2} ({}) | monotony {:.2} | strain {:.0}",
        r.total, r.acwr, r.zone, r.monotony, r.strain);
    println!("rest days {} | hard days {} | balance {:.0}/100 | recommendation: {}",
        r.rest_days, r.hard_days, r.balance, r.recommendation);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1703 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => { print_report(&analyze(&demo_sessions(), DEMO_CHRONIC)); ExitCode::SUCCESS }
        Some("plan") => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1703 plan <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path) {
                Ok(text) => { let (s, c) = parse_input(&text); print_report(&analyze(&s, c)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("cannot read {}: {}", path, e); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {}", path); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("{}", e); ExitCode::FAILURE }
                },
                None => { print!("{}", svg); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{}", e); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1703 <demo|plan <file.json>|grafico [out.svg]|serve|--version>"); ExitCode::FAILURE }
    }
}

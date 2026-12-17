use ara1343::grafico::chart_svg;
use ara1343::json;
use ara1343::nucleo::{demo_graph, graph_from_json, summary_json, Graph, Summary};
use ara1343::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn curiosity_text(code: &str, subject: &str, detail: &str, value: f64, lang: &str) -> String {
    let v = value.round() as i64;
    match (lang, code) {
        ("pt", "hub") => format!("{subject} é o maior hub, tocando {v} vizinhos"),
        ("pt", "diameter") => format!("caminho mais curto mais longo: {v} passos entre {subject}"),
        ("pt", "motif_bridge") => format!("o motivo {subject} conecta {v} filmes"),
        ("pt", "connector_person") => format!("{subject} liga {v} filmes"),
        ("pt", "oldest_film") => format!("filme mais antigo: {subject} ({detail})"),
        ("es", "hub") => format!("{subject} es el mayor centro, tocando {v} vecinos"),
        ("es", "diameter") => format!("camino más corto más largo: {v} pasos entre {subject}"),
        ("es", "motif_bridge") => format!("el motivo {subject} conecta {v} películas"),
        ("es", "connector_person") => format!("{subject} enlaza {v} películas"),
        ("es", "oldest_film") => format!("película más antigua: {subject} ({detail})"),
        (_, "hub") => format!("{subject} is the biggest hub, touching {v} neighbours"),
        (_, "diameter") => format!("longest shortest path: {v} steps between {subject}"),
        (_, "motif_bridge") => format!("the motif {subject} bridges {v} films"),
        (_, "connector_person") => format!("{subject} links {v} films"),
        (_, "oldest_film") => format!("oldest film: {subject} ({detail})"),
        _ => format!("{subject} ({v})"),
    }
}

fn show(graph: &Graph, s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1343 — Explorador de Cinema Clássico (demo, 2026-12-17)",
        "es" => "ARA 1343 — Explorador de Cine Clásico (demo, 2026-12-17)",
        _ => "ARA 1343 — Classic Cinema Explorer (demo, 2026-12-17)",
    };
    println!("{title}");
    println!("{} nodes · {} connections", s.node_count, s.edge_count);
    if let Some(path) = &s.path {
        let names: Vec<String> = path
            .iter()
            .map(|p| match &p.via {
                Some(rel) => format!("—[{rel}]→ {}", p.name),
                None => p.name.clone(),
            })
            .collect();
        println!("shortest path ({} steps): {}", path.len().saturating_sub(1), names.join(" "));
    }
    println!("hubs:");
    for h in s.hubs.iter().take(8) {
        println!(
            "- {:<22} {:<7} degree {:>2} centrality {:.2} closeness {:.2}",
            h.name, h.kind, h.degree, h.centrality, h.closeness
        );
    }
    println!("curiosities:");
    for c in &s.curiosities {
        println!("- [score {:>5.1}] {}", c.score, curiosity_text(&c.code, &c.subject, &c.detail, c.value, lang));
    }
    let _ = graph;
}

fn explore_value(v: &json::Value) -> Result<(Graph, Summary), String> {
    let from = v.get("from").and_then(|x| x.as_str()).map(|s| s.to_string());
    let to = v.get("to").and_then(|x| x.as_str()).map(|s| s.to_string());
    let graph = if v.get("nodes").is_some() {
        graph_from_json(v)?
    } else {
        demo_graph()
    };
    if let (Some(f), Some(t)) = (&from, &to) {
        if graph.node(f).is_none() {
            return Err(format!("unknown node '{f}'"));
        }
        if graph.node(t).is_none() {
            return Err(format!("unknown node '{t}'"));
        }
    }
    let summary = graph.summarize(from.as_deref(), to.as_deref());
    Ok((graph, summary))
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13430").expect("bind 127.0.0.1:13430");
    println!("ARA 1343 Classic Cinema Explorer at http://127.0.0.1:13430");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1343\",\"porta\":13430}");
        } else if first.starts_with("GET /api/demo") {
            let graph = demo_graph();
            let s = graph.summarize(Some("ines-prata"), Some("silent-orchard"));
            respond(&mut stream, "200 OK", "application/json", &summary_json(&graph, &s));
        } else if first.starts_with("POST /api/explore") {
            match json::parse(&body).and_then(|v| explore_value(&v)) {
                Ok((graph, s)) => {
                    respond(&mut stream, "200 OK", "application/json", &summary_json(&graph, &s))
                }
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() {
            lang = args[i + 1].clone();
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    let cmd = rest.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1343 1.0.0"),
        "demo" => {
            let graph = demo_graph();
            let s = graph.summarize(Some("ines-prata"), Some("silent-orchard"));
            show(&graph, &s, &lang);
        }
        "explore" => {
            let path = rest.get(1).map(|s| s.as_str()).unwrap_or("exemplo/grafo.json");
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("cannot read {path}: {e}");
                std::process::exit(1);
            });
            match json::parse(&text).and_then(|v| explore_value(&v)) {
                Ok((graph, s)) => show(&graph, &s, &lang),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let out = rest.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_graph())).unwrap_or_else(|e| {
                eprintln!("cannot write {out}: {e}");
                std::process::exit(1);
            });
            println!("wrote {out}");
        }
        "serve" => serve(),
        _ => {
            eprintln!("usage: ara1343 [demo|explore <file.json>|grafico [out.svg]|serve|--version] [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}

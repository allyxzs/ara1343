use ara1343::grafico::chart_svg;
use ara1343::json;
use ara1343::nucleo::{demo_graph, graph_from_json, summary_json, Edge, Graph, Node};
use ara1343::web::PAGE;
use std::collections::BTreeSet;

fn node(id: &str, kind: &str) -> Node {
    Node { id: id.into(), name: id.into(), kind: kind.into(), year: None }
}

#[test]
fn demo_graph_is_valid_and_connected() {
    let g = demo_graph();
    g.validate().unwrap();
    assert_eq!(g.nodes.len(), 15);
    assert_eq!(g.edges.len(), 21);
    for n in &g.nodes {
        assert!(g.degree(&n.id) > 0, "isolated node {}", n.id);
    }
}

#[test]
fn bfs_finds_shortest_path_with_relations() {
    let g = demo_graph();
    let path = g.shortest_path("ines-prata", "silent-orchard").expect("path exists");
    // Inês → Midnight Tram → Trains → Silent Orchard (3 steps) or equally short.
    assert_eq!(path.len(), 4);
    assert_eq!(path.first().unwrap().id, "ines-prata");
    assert_eq!(path.last().unwrap().id, "silent-orchard");
    assert!(path[0].via.is_none());
    assert!(path[1..].iter().all(|p| p.via.is_some()));
    // Same node: zero-step path.
    assert_eq!(g.shortest_path("ada-vale", "ada-vale").unwrap().len(), 1);
}

#[test]
fn bfs_returns_none_for_unknown_or_disconnected() {
    let g = Graph {
        nodes: vec![node("a", "film"), node("b", "film"), node("c", "person")],
        edges: vec![Edge { a: "a".into(), b: "c".into(), relation: "directed".into() }],
    };
    assert!(g.shortest_path("a", "b").is_none());
    assert!(g.shortest_path("a", "nope").is_none());
}

#[test]
fn degree_and_centrality_are_consistent() {
    let g = demo_graph();
    let hubs = g.hubs();
    assert_eq!(hubs.len(), 15);
    for w in hubs.windows(2) {
        assert!(w[0].degree >= w[1].degree, "hubs sorted by degree");
    }
    let top = &hubs[0];
    assert_eq!(top.degree, g.degree(&top.id));
    assert!((top.centrality - top.degree as f64 / 14.0).abs() < 1e-9);
    assert!(top.closeness > 0.0 && top.closeness <= 1.0);
}

#[test]
fn curiosities_are_ranked_by_score() {
    let g = demo_graph();
    let cur = g.curiosities();
    assert!(cur.len() >= 4);
    for w in cur.windows(2) {
        assert!(w[0].score >= w[1].score, "curiosities ranked");
    }
    let codes: BTreeSet<&str> = cur.iter().map(|c| c.code.as_str()).collect();
    for expected in ["hub", "diameter", "motif_bridge", "connector_person", "oldest_film"] {
        assert!(codes.contains(expected), "missing curiosity {expected}");
    }
    let oldest = cur.iter().find(|c| c.code == "oldest_film").unwrap();
    assert_eq!(oldest.subject, "Silent Orchard");
    assert_eq!(oldest.detail, "1936");
}

#[test]
fn validation_rejects_bad_graphs() {
    let dup = Graph { nodes: vec![node("a", "film"), node("a", "film")], edges: vec![] };
    assert!(dup.validate().is_err());
    let bad_kind = Graph { nodes: vec![node("a", "studio")], edges: vec![] };
    assert!(bad_kind.validate().is_err());
    let ghost = Graph {
        nodes: vec![node("a", "film")],
        edges: vec![Edge { a: "a".into(), b: "ghost".into(), relation: "linked".into() }],
    };
    assert!(ghost.validate().is_err());
    let selfish = Graph {
        nodes: vec![node("a", "film")],
        edges: vec![Edge { a: "a".into(), b: "a".into(), relation: "linked".into() }],
    };
    assert!(selfish.validate().is_err());
}

#[test]
fn example_json_parses_and_explores() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/grafo.json");
    let text = std::fs::read_to_string(path).unwrap();
    let v = json::parse(&text).unwrap();
    let g = graph_from_json(&v).unwrap();
    let s = g.summarize(Some("marco-lume"), Some("the-last-reel"));
    let p = s.path.as_ref().expect("example path exists");
    assert_eq!(p.len(), 4); // Marco → Harbor Lights → Ada → The Last Reel
    let out = summary_json(&g, &s);
    let reparsed = json::parse(&out).unwrap();
    assert_eq!(reparsed.get("node_count").and_then(|x| x.as_num()), Some(7.0));
}

#[test]
fn json_parser_handles_escapes_and_rejects_garbage() {
    let v = json::parse(r#"{"a":"Inês \"Prata\"","b":[1,2.5,null,true]}"#).unwrap();
    assert_eq!(v.get("a").and_then(|x| x.as_str()), Some("Inês \"Prata\""));
    assert!(json::parse("{not json").is_err());
    assert!(json::parse("{} extra").is_err());
}

#[test]
fn grafico_is_deterministic_svg() {
    let g = demo_graph();
    let a = chart_svg(&g);
    let b = chart_svg(&g);
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("Silent Orchard"));
    assert!(a.contains("#22d3ee"), "cyan neon palette");
}

/// Extract i18n keys from one dictionary line like `en:{title:"...",...}`.
fn dict_keys(lang: &str) -> BTreeSet<String> {
    let prefix = format!("{lang}:{{");
    let line = PAGE.lines().find(|l| l.starts_with(&prefix)).expect("dictionary line");
    let bytes = line.as_bytes();
    let mut keys = BTreeSet::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' || bytes[i] == b',' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if j > start && j < bytes.len() && bytes[j] == b':' {
                keys.insert(line[start..j].to_string());
            }
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn trilingual_dictionaries_have_equivalent_keys() {
    let en = dict_keys("en");
    let pt = dict_keys("pt");
    let es = dict_keys("es");
    assert!(en.len() >= 30, "dictionary should be complete, got {}", en.len());
    assert_eq!(en, pt, "EN and PT keys differ");
    assert_eq!(en, es, "EN and ES keys differ");
    for key in ["title", "subtitle", "find", "hubs", "curiosities", "limits"] {
        assert!(en.contains(key), "missing i18n key {key}");
    }
}

#[test]
fn page_has_language_selector_localstorage_and_english_default() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{lang}\"")), "selector for {lang}");
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara1343-lang\")"));
    assert!(PAGE.contains("localStorage.setItem(\"ara1343-lang\""));
    assert!(PAGE.contains("||\"en\""), "English is the default");
    assert!(PAGE.contains("document.documentElement.lang"), "html lang switches");
    assert!(PAGE.contains("flex-wrap:wrap"), "mobile-safe wrapping");
}

#[test]
fn three_readmes_exist_and_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    let pt = std::fs::read_to_string(format!("{root}/README.pt-BR.md")).unwrap();
    let es = std::fs::read_to_string(format!("{root}/README.es.md")).unwrap();
    for (name, text) in [("EN", &en), ("PT", &pt), ("ES", &es)] {
        assert!(text.contains("README.md"), "{name} README links README.md");
        assert!(text.contains("README.pt-BR.md"), "{name} README links PT");
        assert!(text.contains("README.es.md"), "{name} README links ES");
        assert!(text.contains("assets/demo.gif"), "{name} README shows demo.gif");
        assert!(text.contains("assets/print.png"), "{name} README shows print.png");
        assert!(text.contains("assets/grafico.svg"), "{name} README shows grafico.svg");
        assert!(text.contains("127.0.0.1:13430"), "{name} README documents the port");
    }
}

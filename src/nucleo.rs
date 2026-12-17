//! Core graph engine: films / people / motifs, BFS shortest path,
//! degree + closeness centrality and ranked curiosities. Pure and testable.

use crate::json::{escape, Value};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: String,
    pub name: String,
    pub kind: String, // "film" | "person" | "motif"
    pub year: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub a: String,
    pub b: String,
    pub relation: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hub {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub degree: usize,
    pub centrality: f64, // degree / (n-1)
    pub closeness: f64,  // reachable / sum of BFS distances
}

#[derive(Debug, Clone, PartialEq)]
pub struct Curiosity {
    pub code: String,
    pub subject: String,
    pub detail: String,
    pub value: f64,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PathStep {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub via: Option<String>, // relation used to arrive here
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub node_count: usize,
    pub edge_count: usize,
    pub hubs: Vec<Hub>,
    pub curiosities: Vec<Curiosity>,
    pub path: Option<Vec<PathStep>>,
}

impl Graph {
    pub fn validate(&self) -> Result<(), String> {
        if self.nodes.is_empty() {
            return Err("graph has no nodes".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for n in &self.nodes {
            if n.id.is_empty() || n.name.is_empty() {
                return Err("every node needs a non-empty id and name".into());
            }
            if !matches!(n.kind.as_str(), "film" | "person" | "motif") {
                return Err(format!("node '{}' has unknown kind '{}' (film|person|motif)", n.id, n.kind));
            }
            if !seen.insert(n.id.clone()) {
                return Err(format!("duplicate node id '{}'", n.id));
            }
        }
        for e in &self.edges {
            if e.a == e.b {
                return Err(format!("self-loop on node '{}'", e.a));
            }
            for end in [&e.a, &e.b] {
                if !seen.contains(end) {
                    return Err(format!("edge references unknown node '{end}'"));
                }
            }
        }
        Ok(())
    }

    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Undirected adjacency: id -> sorted list of (neighbour id, relation).
    fn adjacency(&self) -> BTreeMap<String, Vec<(String, String)>> {
        let mut adj: BTreeMap<String, Vec<(String, String)>> =
            self.nodes.iter().map(|n| (n.id.clone(), Vec::new())).collect();
        for e in &self.edges {
            adj.get_mut(&e.a).unwrap().push((e.b.clone(), e.relation.clone()));
            adj.get_mut(&e.b).unwrap().push((e.a.clone(), e.relation.clone()));
        }
        for list in adj.values_mut() {
            list.sort();
            list.dedup();
        }
        adj
    }

    pub fn degree(&self, id: &str) -> usize {
        self.adjacency().get(id).map(|v| v.len()).unwrap_or(0)
    }

    /// BFS distances from `start` to every reachable node.
    fn distances(&self, start: &str) -> BTreeMap<String, usize> {
        let adj = self.adjacency();
        let mut dist = BTreeMap::new();
        let mut queue = VecDeque::new();
        dist.insert(start.to_string(), 0usize);
        queue.push_back(start.to_string());
        while let Some(cur) = queue.pop_front() {
            let d = dist[&cur];
            if let Some(neigh) = adj.get(&cur) {
                for (next, _) in neigh {
                    if !dist.contains_key(next) {
                        dist.insert(next.clone(), d + 1);
                        queue.push_back(next.clone());
                    }
                }
            }
        }
        dist
    }

    /// Shortest path (BFS) between two node ids; None if unreachable/unknown.
    pub fn shortest_path(&self, from: &str, to: &str) -> Option<Vec<PathStep>> {
        if self.node(from).is_none() || self.node(to).is_none() {
            return None;
        }
        let adj = self.adjacency();
        let mut prev: BTreeMap<String, (String, String)> = BTreeMap::new();
        let mut seen = std::collections::BTreeSet::new();
        let mut queue = VecDeque::new();
        seen.insert(from.to_string());
        queue.push_back(from.to_string());
        while let Some(cur) = queue.pop_front() {
            if cur == to {
                break;
            }
            if let Some(neigh) = adj.get(&cur) {
                for (next, rel) in neigh {
                    if seen.insert(next.clone()) {
                        prev.insert(next.clone(), (cur.clone(), rel.clone()));
                        queue.push_back(next.clone());
                    }
                }
            }
        }
        if from != to && !prev.contains_key(to) {
            return None;
        }
        let mut ids = vec![to.to_string()];
        let mut vias: Vec<Option<String>> = vec![None];
        let mut cur = to.to_string();
        while cur != from {
            let (p, rel) = prev.get(&cur)?.clone();
            *vias.last_mut().unwrap() = Some(rel);
            ids.push(p.clone());
            vias.push(None);
            cur = p;
        }
        ids.reverse();
        vias.reverse();
        Some(
            ids.iter()
                .zip(vias.iter())
                .map(|(id, via)| {
                    let n = self.node(id).unwrap();
                    PathStep { id: id.clone(), name: n.name.clone(), kind: n.kind.clone(), via: via.clone() }
                })
                .collect(),
        )
    }

    pub fn hubs(&self) -> Vec<Hub> {
        let adj = self.adjacency();
        let n = self.nodes.len();
        let mut hubs: Vec<Hub> = self
            .nodes
            .iter()
            .map(|node| {
                let degree = adj.get(&node.id).map(|v| v.len()).unwrap_or(0);
                let dist = self.distances(&node.id);
                let reachable = dist.len().saturating_sub(1) as f64;
                let sum: usize = dist.values().sum();
                Hub {
                    id: node.id.clone(),
                    name: node.name.clone(),
                    kind: node.kind.clone(),
                    degree,
                    centrality: if n > 1 { degree as f64 / (n - 1) as f64 } else { 0.0 },
                    closeness: if sum > 0 { reachable / sum as f64 } else { 0.0 },
                }
            })
            .collect();
        hubs.sort_by(|x, y| {
            y.degree.cmp(&x.degree).then(y.closeness.partial_cmp(&x.closeness).unwrap()).then(x.id.cmp(&y.id))
        });
        hubs
    }

    pub fn curiosities(&self) -> Vec<Curiosity> {
        let hubs = self.hubs();
        let adj = self.adjacency();
        let mut out: Vec<Curiosity> = Vec::new();
        if let Some(top) = hubs.first() {
            out.push(Curiosity {
                code: "hub".into(),
                subject: top.name.clone(),
                detail: top.kind.clone(),
                value: top.degree as f64,
                score: top.degree as f64 * 10.0,
            });
        }
        // Diameter: longest shortest path between any pair.
        let mut best = (0usize, String::new(), String::new());
        for n in &self.nodes {
            for (other, d) in self.distances(&n.id) {
                if d > best.0 || (d == best.0 && (n.id.clone(), other.clone()) < (best.1.clone(), best.2.clone())) {
                    best = (d, n.id.clone(), other);
                }
            }
        }
        if best.0 > 0 {
            let a = self.node(&best.1).map(|n| n.name.clone()).unwrap_or_default();
            let b = self.node(&best.2).map(|n| n.name.clone()).unwrap_or_default();
            out.push(Curiosity {
                code: "diameter".into(),
                subject: format!("{a} ↔ {b}"),
                detail: String::new(),
                value: best.0 as f64,
                score: best.0 as f64 * 12.0,
            });
        }
        // Motif bridging the most films; person linking the most films.
        for (kind, code, weight) in [("motif", "motif_bridge", 9.0), ("person", "connector_person", 8.0)] {
            let mut winner: Option<(&Node, usize)> = None;
            for n in self.nodes.iter().filter(|n| n.kind == kind) {
                let films = adj
                    .get(&n.id)
                    .map(|list| {
                        list.iter()
                            .filter(|(id, _)| self.node(id).map(|m| m.kind == "film").unwrap_or(false))
                            .count()
                    })
                    .unwrap_or(0);
                if winner.map(|(_, c)| films > c).unwrap_or(films > 0) {
                    winner = Some((n, films));
                }
            }
            if let Some((n, films)) = winner {
                out.push(Curiosity {
                    code: code.into(),
                    subject: n.name.clone(),
                    detail: String::new(),
                    value: films as f64,
                    score: films as f64 * weight,
                });
            }
        }
        if let Some(oldest) = self
            .nodes
            .iter()
            .filter(|n| n.kind == "film" && n.year.is_some())
            .min_by(|x, y| x.year.cmp(&y.year).then(x.id.cmp(&y.id)))
        {
            let year = oldest.year.unwrap();
            out.push(Curiosity {
                code: "oldest_film".into(),
                subject: oldest.name.clone(),
                detail: year.to_string(),
                value: year as f64,
                score: ((1960 - year).max(0) as f64) / 2.0,
            });
        }
        out.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap().then(x.code.cmp(&y.code)));
        out
    }

    pub fn summarize(&self, from: Option<&str>, to: Option<&str>) -> Summary {
        Summary {
            node_count: self.nodes.len(),
            edge_count: self.edges.len(),
            hubs: self.hubs(),
            curiosities: self.curiosities(),
            path: match (from, to) {
                (Some(f), Some(t)) => self.shortest_path(f, t),
                _ => None,
            },
        }
    }
}

/// Fictional, fixed demo constellation (reference date 2026-12-17).
pub fn demo_graph() -> Graph {
    let node = |id: &str, name: &str, kind: &str, year: Option<i64>| Node {
        id: id.into(),
        name: name.into(),
        kind: kind.into(),
        year,
    };
    let edge = |a: &str, b: &str, relation: &str| Edge { a: a.into(), b: b.into(), relation: relation.into() };
    Graph {
        nodes: vec![
            node("silent-orchard", "Silent Orchard", "film", Some(1936)),
            node("velvet-reel", "The Velvet Reel", "film", Some(1942)),
            node("midnight-tram", "Midnight Tram", "film", Some(1948)),
            node("crimson-letter", "The Crimson Letter", "film", Some(1950)),
            node("paper-moon", "Paper Moon Serenade", "film", Some(1953)),
            node("glass-harbor", "The Glass Harbor", "film", Some(1957)),
            node("ada-vale", "Ada Vale", "person", None),
            node("marco-lume", "Marco Lume", "person", None),
            node("ines-prata", "Inês Prata", "person", None),
            node("tomas-rey", "Tomás Rey", "person", None),
            node("lena-faro", "Lena Faro", "person", None),
            node("motif-rain", "Rain", "motif", None),
            node("motif-mirrors", "Mirrors", "motif", None),
            node("motif-trains", "Trains", "motif", None),
            node("motif-letters", "Lost letters", "motif", None),
        ],
        edges: vec![
            edge("ada-vale", "velvet-reel", "directed"),
            edge("ada-vale", "glass-harbor", "directed"),
            edge("ada-vale", "silent-orchard", "directed"),
            edge("marco-lume", "velvet-reel", "starred"),
            edge("marco-lume", "midnight-tram", "starred"),
            edge("ines-prata", "paper-moon", "starred"),
            edge("ines-prata", "crimson-letter", "starred"),
            edge("ines-prata", "midnight-tram", "starred"),
            edge("tomas-rey", "paper-moon", "scored"),
            edge("tomas-rey", "silent-orchard", "scored"),
            edge("lena-faro", "glass-harbor", "edited"),
            edge("lena-faro", "crimson-letter", "edited"),
            edge("velvet-reel", "motif-mirrors", "features"),
            edge("glass-harbor", "motif-rain", "features"),
            edge("glass-harbor", "motif-mirrors", "features"),
            edge("midnight-tram", "motif-trains", "features"),
            edge("midnight-tram", "motif-rain", "features"),
            edge("crimson-letter", "motif-letters", "features"),
            edge("paper-moon", "motif-letters", "features"),
            edge("paper-moon", "motif-rain", "features"),
            edge("silent-orchard", "motif-trains", "features"),
        ],
    }
}

pub fn graph_from_json(v: &Value) -> Result<Graph, String> {
    let nodes_v = v.get("nodes").and_then(|x| x.as_arr()).ok_or("missing 'nodes' array")?;
    let edges_v = v.get("edges").and_then(|x| x.as_arr()).ok_or("missing 'edges' array")?;
    let mut nodes = Vec::new();
    for item in nodes_v {
        nodes.push(Node {
            id: item.get("id").and_then(|x| x.as_str()).ok_or("node missing 'id'")?.to_string(),
            name: item.get("name").and_then(|x| x.as_str()).ok_or("node missing 'name'")?.to_string(),
            kind: item.get("kind").and_then(|x| x.as_str()).unwrap_or("film").to_string(),
            year: item.get("year").and_then(|x| x.as_num()).map(|y| y as i64),
        });
    }
    let mut edges = Vec::new();
    for item in edges_v {
        edges.push(Edge {
            a: item.get("a").and_then(|x| x.as_str()).ok_or("edge missing 'a'")?.to_string(),
            b: item.get("b").and_then(|x| x.as_str()).ok_or("edge missing 'b'")?.to_string(),
            relation: item.get("relation").and_then(|x| x.as_str()).unwrap_or("linked").to_string(),
        });
    }
    let graph = Graph { nodes, edges };
    graph.validate()?;
    Ok(graph)
}

pub fn summary_json(graph: &Graph, s: &Summary) -> String {
    let nodes: Vec<String> = graph
        .nodes
        .iter()
        .map(|n| {
            let hub = s.hubs.iter().find(|h| h.id == n.id);
            format!(
                "{{\"id\":\"{}\",\"name\":\"{}\",\"kind\":\"{}\",\"year\":{},\"degree\":{},\"centrality\":{:.4}}}",
                escape(&n.id),
                escape(&n.name),
                escape(&n.kind),
                n.year.map(|y| y.to_string()).unwrap_or_else(|| "null".into()),
                hub.map(|h| h.degree).unwrap_or(0),
                hub.map(|h| h.centrality).unwrap_or(0.0)
            )
        })
        .collect();
    let edges: Vec<String> = graph
        .edges
        .iter()
        .map(|e| {
            format!(
                "{{\"a\":\"{}\",\"b\":\"{}\",\"relation\":\"{}\"}}",
                escape(&e.a),
                escape(&e.b),
                escape(&e.relation)
            )
        })
        .collect();
    let hubs: Vec<String> = s
        .hubs
        .iter()
        .map(|h| {
            format!(
                "{{\"id\":\"{}\",\"name\":\"{}\",\"kind\":\"{}\",\"degree\":{},\"centrality\":{:.4},\"closeness\":{:.4}}}",
                escape(&h.id),
                escape(&h.name),
                escape(&h.kind),
                h.degree,
                h.centrality,
                h.closeness
            )
        })
        .collect();
    let curiosities: Vec<String> = s
        .curiosities
        .iter()
        .map(|c| {
            format!(
                "{{\"code\":\"{}\",\"subject\":\"{}\",\"detail\":\"{}\",\"value\":{:.2},\"score\":{:.2}}}",
                escape(&c.code),
                escape(&c.subject),
                escape(&c.detail),
                c.value,
                c.score
            )
        })
        .collect();
    let path = match &s.path {
        Some(steps) => {
            let items: Vec<String> = steps
                .iter()
                .map(|p| {
                    format!(
                        "{{\"id\":\"{}\",\"name\":\"{}\",\"kind\":\"{}\",\"via\":{}}}",
                        escape(&p.id),
                        escape(&p.name),
                        escape(&p.kind),
                        p.via
                            .as_ref()
                            .map(|v| format!("\"{}\"", escape(v)))
                            .unwrap_or_else(|| "null".into())
                    )
                })
                .collect();
            format!("[{}]", items.join(","))
        }
        None => "null".to_string(),
    };
    format!(
        "{{\"nodes\":[{}],\"edges\":[{}],\"node_count\":{},\"edge_count\":{},\"hubs\":[{}],\"curiosities\":[{}],\"path\":{}}}",
        nodes.join(","),
        edges.join(","),
        s.node_count,
        s.edge_count,
        hubs.join(","),
        curiosities.join(","),
        path
    )
}

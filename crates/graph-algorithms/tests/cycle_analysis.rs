use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use graph_algorithms::{
    AnalysisError, Cycle, enumerate_cycles, has_cycle, strongly_connected_components,
};
use graph_core::{Digraph, Edge, Graph, GraphError, NodeId};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn load_fixture_graph(filename: &str) -> Graph {
    let path = repo_root().join(filename);
    let content = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()));
    let mut lines = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty());
    let header = lines.next().expect("missing header line");
    let mut header_parts = header.split_whitespace();
    let n: usize = header_parts
        .next()
        .expect("missing node count")
        .parse()
        .expect("invalid node count");
    let m: usize = header_parts
        .next()
        .expect("missing edge count")
        .parse()
        .expect("invalid edge count");
    assert!(header_parts.next().is_none(), "unexpected header token");

    let mut edges = Vec::with_capacity(m);
    for line in lines {
        let mut parts = line.split_whitespace();
        let from: usize = parts
            .next()
            .expect("missing from")
            .parse()
            .expect("invalid from");
        let to: usize = parts
            .next()
            .expect("missing to")
            .parse()
            .expect("invalid to");
        assert!(parts.next().is_none(), "unexpected edge token");
        edges.push(Edge::new(from, to));
    }
    assert_eq!(edges.len(), m, "edge count mismatch in {filename}");
    Graph::from_edges(n, edges).expect("valid fixture graph")
}

/// Minimal std-only JSON parser helpers for the known structure of
/// `verification/reference/*.json`.
fn parse_json_usize_field(json: &str, key: &str) -> usize {
    let needle = format!("\"{key}\":");
    let start = json
        .find(&needle)
        .unwrap_or_else(|| panic!("missing JSON key {key}"))
        + needle.len();
    let rest = json[start..].trim_start();
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("invalid usize for {key}: {e}"))
}

fn parse_json_nested_usize_arrays(json: &str, key: &str) -> Vec<Vec<usize>> {
    let needle = format!("\"{key}\":");
    let start = json
        .find(&needle)
        .unwrap_or_else(|| panic!("missing JSON key {key}"))
        + needle.len();
    let bytes = json.as_bytes();
    let mut i = start;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    assert_eq!(bytes[i], b'[', "expected '[' for {key}");
    i += 1;

    let mut outer = Vec::new();
    loop {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        assert!(i < bytes.len(), "unexpected EOF in {key}");
        if bytes[i] == b']' {
            break;
        }
        assert_eq!(bytes[i], b'[', "expected inner '[' in {key}");
        i += 1;
        let mut inner = Vec::new();
        loop {
            while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
                i += 1;
            }
            assert!(i < bytes.len(), "unexpected EOF in inner array of {key}");
            if bytes[i] == b']' {
                i += 1;
                break;
            }
            let num_start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            assert!(num_start < i, "expected integer in {key}");
            let val: usize = json[num_start..i].parse().expect("valid integer");
            inner.push(val);
        }
        outer.push(inner);
    }
    outer
}

fn cycle_nodes(cycles: &[Cycle]) -> Vec<Vec<NodeId>> {
    cycles.iter().map(|c| c.nodes().to_vec()).collect()
}

fn unique_cyclic_nodes(cycles: &[Cycle]) -> usize {
    let mut set = BTreeSet::new();
    for c in cycles {
        for &node in c.nodes() {
            set.insert(node);
        }
    }
    set.len()
}

/// Independent brute-force SCCs via transitive closure (Warshall's algorithm).
fn brute_force_sccs(graph: &Graph) -> Vec<Vec<NodeId>> {
    let n = graph.node_count();
    let mut reach = vec![vec![false; n]; n];
    for (u, row) in reach.iter_mut().enumerate() {
        row[u] = true;
        for &v in graph.neighbors(u).unwrap() {
            row[v] = true;
        }
    }
    for k in 0..n {
        for i in 0..n {
            if reach[i][k] {
                let row_k = reach[k].clone();
                for (cell_ij, &cell_kj) in reach[i].iter_mut().zip(row_k.iter()) {
                    if cell_kj {
                        *cell_ij = true;
                    }
                }
            }
        }
    }

    let mut assigned = vec![false; n];
    let mut sccs = Vec::new();
    for u in 0..n {
        if assigned[u] {
            continue;
        }
        let mut comp = Vec::new();
        for v in u..n {
            if reach[u][v] && reach[v][u] {
                assigned[v] = true;
                comp.push(v);
            }
        }
        sccs.push(comp);
    }
    sccs
}

/// Independent brute-force canonical simple cycles for tiny graphs (`n <= 3`).
fn brute_force_cycles(graph: &Graph) -> Vec<Vec<NodeId>> {
    let n = graph.node_count();
    let mut results = Vec::new();

    fn backtrack(
        graph: &Graph,
        start: usize,
        curr: usize,
        used: &mut [bool],
        path: &mut Vec<usize>,
        results: &mut Vec<Vec<usize>>,
    ) {
        if graph.has_edge(curr, start).unwrap() {
            results.push(path.clone());
        }
        for next in (start + 1)..graph.node_count() {
            if !used[next] && graph.has_edge(curr, next).unwrap() {
                used[next] = true;
                path.push(next);
                backtrack(graph, start, next, used, path, results);
                path.pop();
                used[next] = false;
            }
        }
    }

    let mut used = vec![false; n];
    let mut path = Vec::new();
    for start in 0..n {
        used[start] = true;
        path.push(start);
        backtrack(graph, start, start, &mut used, &mut path, &mut results);
        path.pop();
        used[start] = false;
    }

    results.sort_unstable();
    results
}

#[test]
fn analysis_error_formatting_and_source() {
    let err_source = AnalysisError::InvalidSource {
        source: 7,
        node_count: 5,
    };
    assert_eq!(
        err_source.to_string(),
        "invalid source node 7 for graph with 5 nodes"
    );
    assert!(err_source.source().is_none());

    let err_cyclic = AnalysisError::CyclicGraph;
    assert_eq!(err_cyclic.to_string(), "graph contains a directed cycle");
    assert!(err_cyclic.source().is_none());

    let err_inv = AnalysisError::InternalInvariant {
        detail: "test invariant",
    };
    assert!(err_inv.to_string().contains("test invariant"));
    assert!(err_inv.source().is_none());

    let core_err = GraphError::InvalidEndpoint {
        node: 3,
        node_count: 2,
    };
    let wrapped: AnalysisError = core_err.clone().into();
    assert_eq!(wrapped.to_string(), core_err.to_string());
    assert!(wrapped.source().is_some());
}

#[test]
fn empty_acyclic_and_isolate_graphs() {
    let empty = Graph::new(0);
    assert!(!has_cycle(&empty));
    assert!(strongly_connected_components(&empty).is_empty());
    assert!(enumerate_cycles(&empty).is_empty());

    let isolates = Graph::new(4);
    assert!(!has_cycle(&isolates));
    assert_eq!(
        strongly_connected_components(&isolates),
        vec![vec![0], vec![1], vec![2], vec![3]]
    );
    assert!(enumerate_cycles(&isolates).is_empty());

    // Acyclic diamond + isolate
    let dag = Graph::from_edges(
        5,
        [
            Edge::new(0, 1),
            Edge::new(0, 2),
            Edge::new(1, 3),
            Edge::new(2, 3),
        ],
    )
    .unwrap();
    assert!(!has_cycle(&dag));
    assert_eq!(
        strongly_connected_components(&dag),
        vec![vec![0], vec![1], vec![2], vec![3], vec![4]]
    );
    assert!(enumerate_cycles(&dag).is_empty());
}

#[test]
fn self_loops_and_cyclic_vs_downstream_nodes() {
    // 0 -> 0 (self-loop), 0 -> 1 -> 2 (downstream acyclic)
    let g1 = Graph::from_edges(3, [Edge::new(0, 0), Edge::new(0, 1), Edge::new(1, 2)]).unwrap();
    assert!(has_cycle(&g1));
    assert_eq!(
        strongly_connected_components(&g1),
        vec![vec![0], vec![1], vec![2]]
    );
    assert_eq!(cycle_nodes(&enumerate_cycles(&g1)), vec![vec![0]]);

    // Self-loop inside a larger SCC: {0, 1} with 0->0, 0->1, 1->0, 1->1, plus downstream 1->2
    let g2 = Graph::from_edges(
        3,
        [
            Edge::new(0, 0),
            Edge::new(0, 1),
            Edge::new(1, 0),
            Edge::new(1, 1),
            Edge::new(1, 2),
        ],
    )
    .unwrap();
    assert!(has_cycle(&g2));
    assert_eq!(
        strongly_connected_components(&g2),
        vec![vec![0, 1], vec![2]]
    );
    assert_eq!(
        cycle_nodes(&enumerate_cycles(&g2)),
        vec![vec![0], vec![0, 1], vec![1]]
    );
}

#[test]
fn overlapping_and_disconnected_cycles_no_global_visited_bug() {
    // Two overlapping cycles sharing node 3: 0->1->3->0 and 0->2->3->0,
    // plus a disconnected cycle 4->5->4.
    let g = Graph::from_edges(
        6,
        [
            Edge::new(0, 1),
            Edge::new(0, 2),
            Edge::new(1, 3),
            Edge::new(2, 3),
            Edge::new(3, 0),
            Edge::new(4, 5),
            Edge::new(5, 4),
        ],
    )
    .unwrap();
    assert!(has_cycle(&g));
    assert_eq!(
        strongly_connected_components(&g),
        vec![vec![0, 1, 2, 3], vec![4, 5]]
    );
    assert_eq!(
        cycle_nodes(&enumerate_cycles(&g)),
        vec![vec![0, 1, 3], vec![0, 2, 3], vec![4, 5]]
    );
}

#[test]
fn dense_triangle_k3_with_and_without_self_loops() {
    let mut edges_no_loops = Vec::new();
    for u in 0..3 {
        for v in 0..3 {
            if u != v {
                edges_no_loops.push(Edge::new(u, v));
            }
        }
    }
    let k3 = Graph::from_edges(3, edges_no_loops.clone()).unwrap();
    assert!(has_cycle(&k3));
    assert_eq!(strongly_connected_components(&k3), vec![vec![0, 1, 2]]);
    assert_eq!(
        cycle_nodes(&enumerate_cycles(&k3)),
        vec![
            vec![0, 1],
            vec![0, 1, 2],
            vec![0, 2],
            vec![0, 2, 1],
            vec![1, 2],
        ]
    );

    let mut edges_with_loops = edges_no_loops;
    for u in 0..3 {
        edges_with_loops.push(Edge::new(u, u));
    }
    let k3_loops = Graph::from_edges(3, edges_with_loops).unwrap();
    assert!(has_cycle(&k3_loops));
    assert_eq!(
        strongly_connected_components(&k3_loops),
        vec![vec![0, 1, 2]]
    );
    assert_eq!(
        cycle_nodes(&enumerate_cycles(&k3_loops)),
        vec![
            vec![0],
            vec![0, 1],
            vec![0, 1, 2],
            vec![0, 2],
            vec![0, 2, 1],
            vec![1],
            vec![1, 2],
            vec![2],
        ]
    );
}

#[test]
fn exhaustive_tiny_graphs_match_independent_oracle() {
    for n in 0..=3usize {
        let num_pairs = n * n;
        let total_graphs = 1usize << num_pairs;
        for mask in 0..total_graphs {
            let mut edges = Vec::new();
            for bit in 0..num_pairs {
                if (mask & (1 << bit)) != 0 {
                    edges.push(Edge::new(bit / n, bit % n));
                }
            }
            let graph = Graph::from_edges(n, edges).unwrap();
            let expected_sccs = brute_force_sccs(&graph);
            let expected_cycles = brute_force_cycles(&graph);
            let expected_has_cycle = !expected_cycles.is_empty();

            assert_eq!(
                has_cycle(&graph),
                expected_has_cycle,
                "has_cycle mismatch for n={n}, mask={mask}"
            );
            assert_eq!(
                strongly_connected_components(&graph),
                expected_sccs,
                "SCC mismatch for n={n}, mask={mask}"
            );
            assert_eq!(
                cycle_nodes(&enumerate_cycles(&graph)),
                expected_cycles,
                "enumerate_cycles mismatch for n={n}, mask={mask}"
            );
        }
    }
}

#[test]
fn reference_graph1_and_graph2_exact_match() {
    let cases = [
        (
            "graph1_simple_50.txt",
            "verification/reference/graph1_simple_50.json",
            5usize,
            11usize,
        ),
        (
            "graph2_complex_300.txt",
            "verification/reference/graph2_complex_300.json",
            26usize,
            82usize,
        ),
    ];

    for (graph_file, json_file, expected_cycle_count, expected_cyclic_nodes) in cases {
        let graph = load_fixture_graph(graph_file);
        let json_path = repo_root().join(json_file);
        let json = fs::read_to_string(&json_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", json_path.display()));

        let ref_sccs = parse_json_nested_usize_arrays(&json, "sccs");
        let ref_cycles = parse_json_nested_usize_arrays(&json, "cycles");
        let ref_cyclic_nodes = parse_json_usize_field(&json, "cyclic_node_count");

        assert_eq!(ref_cycles.len(), expected_cycle_count);
        assert_eq!(ref_cyclic_nodes, expected_cyclic_nodes);

        assert!(has_cycle(&graph));
        let sccs = strongly_connected_components(&graph);
        assert_eq!(sccs, ref_sccs, "SCC mismatch for {graph_file}");

        let cycles = enumerate_cycles(&graph);
        assert_eq!(
            cycle_nodes(&cycles),
            ref_cycles,
            "cycles mismatch for {graph_file}"
        );
        assert_eq!(
            unique_cyclic_nodes(&cycles),
            ref_cyclic_nodes,
            "cyclic node count mismatch for {graph_file}"
        );
    }
}

struct CustomDigraph {
    adj: Vec<Vec<NodeId>>,
    edges: usize,
}

impl Digraph for CustomDigraph {
    fn node_count(&self) -> usize {
        self.adj.len()
    }

    fn edge_count(&self) -> usize {
        self.edges
    }

    fn neighbors(&self, node: NodeId) -> Option<&[NodeId]> {
        self.adj.get(node).map(Vec::as_slice)
    }
}

#[test]
fn works_with_custom_digraph_implementation() {
    let custom = CustomDigraph {
        adj: vec![vec![1], vec![2], vec![0, 3], vec![]],
        edges: 4,
    };
    assert!(has_cycle(&custom));
    assert_eq!(
        strongly_connected_components(&custom),
        vec![vec![0, 1, 2], vec![3]]
    );
    assert_eq!(cycle_nodes(&enumerate_cycles(&custom)), vec![vec![0, 1, 2]]);
}

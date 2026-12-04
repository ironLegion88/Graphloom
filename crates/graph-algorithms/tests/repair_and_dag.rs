use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use graph_algorithms::{
    AnalysisError, Dag, enumerate_cycles, has_cycle, resolve_cycles, topological_order,
};
use graph_core::{Digraph, Edge, Graph, NodeId};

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

fn parse_json_nested_usize_arrays(json: &str, key: &str) -> Vec<Vec<usize>> {
    let needle = format!("\"{key}\":");
    let start = json
        .find(&needle)
        .unwrap_or_else(|| panic!("missing JSON key {key}"))
        + needle.len();
    let rest = json[start..].trim_start();
    assert!(
        rest.starts_with('['),
        "expected '[' after key {key} in JSON"
    );

    let mut depth = 0usize;
    let mut end_idx = None;
    for (idx, ch) in rest.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    end_idx = Some(idx);
                    break;
                }
            }
            _ => {}
        }
    }
    let slice = &rest[1..end_idx.expect("unclosed JSON array")];
    let mut result = Vec::new();
    let mut current: Option<Vec<usize>> = None;
    let mut num_buf = String::new();

    for ch in slice.chars() {
        if ch.is_ascii_digit() {
            num_buf.push(ch);
        } else {
            if !num_buf.is_empty() {
                let val: usize = num_buf.parse().expect("valid integer");
                num_buf.clear();
                current
                    .as_mut()
                    .expect("number outside inner array")
                    .push(val);
            }
            match ch {
                '[' => {
                    assert!(current.is_none(), "unexpected nested '['");
                    current = Some(Vec::new());
                }
                ']' => {
                    result.push(current.take().expect("unmatched ']'"));
                }
                _ => {}
            }
        }
    }
    result
}

fn assert_valid_topological_order(graph: &impl Digraph, order: &[NodeId]) {
    let n = graph.node_count();
    assert_eq!(order.len(), n, "topological order must include all nodes");

    let mut pos = vec![None; n];
    for (idx, &node) in order.iter().enumerate() {
        assert!(
            node < n,
            "topological order contains out-of-range node {node}"
        );
        assert!(
            pos[node].is_none(),
            "duplicate node {node} in topological order"
        );
        pos[node] = Some(idx);
    }

    for u in 0..n {
        let u_pos = pos[u].expect("missing node");
        for &v in graph.neighbors(u).expect("valid node") {
            let v_pos = pos[v].expect("missing target node");
            assert!(
                u_pos < v_pos,
                "edge {u} -> {v} violates topological order ({u_pos} >= {v_pos})"
            );
        }
    }
}

fn collect_edges(graph: &Graph) -> BTreeSet<Edge> {
    let mut edges = BTreeSet::new();
    for u in 0..graph.node_count() {
        for &v in graph.neighbors(u).expect("valid node") {
            edges.insert(Edge::new(u, v));
        }
    }
    edges
}

fn assert_repair_invariants(original: &Graph, expected_snapshot: &BTreeSet<Edge>) {
    let resolution = resolve_cycles(original).expect("repair succeeds");
    let dag = resolution.dag();
    let repaired = dag.graph();
    let removed = resolution.removed_edges();

    // Original graph remains unchanged.
    assert_eq!(collect_edges(original), *expected_snapshot);

    // Node count is preserved and no node is lost.
    assert_eq!(repaired.node_count(), original.node_count());
    assert_eq!(dag.topological_order().len(), original.node_count());

    // Repaired graph is genuinely acyclic.
    assert!(!has_cycle(repaired));
    assert!(enumerate_cycles(repaired).is_empty());

    // Topological order is valid for the repaired graph.
    assert_valid_topological_order(repaired, dag.topological_order());
    assert_eq!(
        topological_order(repaired).expect("repaired graph is acyclic"),
        dag.topological_order()
    );

    // Removed edges are sorted lexicographically and unique.
    for pair in removed.windows(2) {
        assert!(pair[0] < pair[1], "removed edges must be strictly sorted");
    }

    // Retained subgraph property & no removed edge survives.
    let original_edges = collect_edges(original);
    let repaired_edges = collect_edges(repaired);
    let removed_set: BTreeSet<Edge> = removed.iter().copied().collect();

    assert_eq!(removed_set.len(), removed.len());
    assert!(repaired_edges.is_subset(&original_edges));
    assert!(removed_set.is_subset(&original_edges));
    assert!(repaired_edges.is_disjoint(&removed_set));
    assert_eq!(
        repaired_edges.len() + removed_set.len(),
        original_edges.len()
    );
    assert_eq!(repaired.edge_count(), repaired_edges.len());

    for &edge in removed {
        assert!(
            !repaired
                .has_edge(edge.from, edge.to)
                .expect("valid endpoints"),
            "removed edge {edge:?} survived in repaired DAG"
        );
    }
}

#[test]
fn empty_and_isolate_graphs() {
    let empty = Graph::new(0);
    assert_eq!(
        topological_order(&empty).expect("empty is DAG"),
        Vec::<NodeId>::new()
    );
    let empty_dag = Dag::try_new(empty.clone()).expect("empty DAG");
    assert_eq!(empty_dag.graph().node_count(), 0);
    assert_eq!(empty_dag.topological_order(), &[]);
    let empty_res = resolve_cycles(&empty).expect("empty repair");
    assert!(empty_res.removed_edges().is_empty());
    assert_eq!(empty_res.dag().graph().node_count(), 0);

    let isolates = Graph::new(5);
    assert_eq!(
        topological_order(&isolates).expect("isolates are DAG"),
        vec![0, 1, 2, 3, 4]
    );
    let iso_dag = Dag::try_new(isolates.clone()).expect("isolates DAG");
    assert_valid_topological_order(iso_dag.graph(), iso_dag.topological_order());
    assert_repair_invariants(&isolates, &BTreeSet::new());
}

#[test]
fn acyclic_graph_preserved_and_separate() {
    let edges = vec![
        Edge::new(0, 1),
        Edge::new(0, 2),
        Edge::new(1, 3),
        Edge::new(2, 3),
        Edge::new(3, 4),
    ];
    let original = Graph::from_edges(6, edges).expect("valid DAG");
    let snapshot = collect_edges(&original);

    let res = resolve_cycles(&original).expect("acyclic repair succeeds");
    assert!(res.removed_edges().is_empty());
    assert_eq!(collect_edges(res.dag().graph()), snapshot);
    assert_eq!(res.dag().graph().node_count(), 6);
    assert_repair_invariants(&original, &snapshot);

    // Deterministic Kahn FIFO with ascending initial ready nodes:
    // Ready initially: [0, 4? no 4 has indegree 1, 5 has indegree 0] -> [0, 5]
    // Pop 0 -> 1, 2 become ready -> [5, 1, 2]
    // Pop 5 -> [1, 2]
    // Pop 1 -> [2]
    // Pop 2 -> 3 becomes ready -> [3]
    // Pop 3 -> 4 becomes ready -> [4]
    assert_eq!(res.dag().topological_order(), &[0, 5, 1, 2, 3, 4]);
}

#[test]
fn dag_try_new_rejects_cyclic_and_self_loop_graphs() {
    let self_loop = Graph::from_edges(2, [Edge::new(1, 1)]).expect("valid graph");
    assert_eq!(
        topological_order(&self_loop),
        Err(AnalysisError::CyclicGraph)
    );
    assert!(matches!(
        Dag::try_new(self_loop.clone()),
        Err(AnalysisError::CyclicGraph)
    ));
    let sl_snapshot = collect_edges(&self_loop);
    let sl_res = resolve_cycles(&self_loop).expect("self-loop repair");
    assert_eq!(sl_res.removed_edges(), &[Edge::new(1, 1)]);
    assert_repair_invariants(&self_loop, &sl_snapshot);

    let two_cycle = Graph::from_edges(2, [Edge::new(0, 1), Edge::new(1, 0)]).expect("valid graph");
    assert!(matches!(
        Dag::try_new(two_cycle),
        Err(AnalysisError::CyclicGraph)
    ));

    let cycle_with_downstream = Graph::from_edges(
        4,
        [
            Edge::new(0, 1),
            Edge::new(1, 2),
            Edge::new(2, 0),
            Edge::new(2, 3),
        ],
    )
    .expect("valid graph");
    assert!(matches!(
        Dag::try_new(cycle_with_downstream),
        Err(AnalysisError::CyclicGraph)
    ));
}

#[test]
fn assignment_five_node_example_repair() {
    let graph = Graph::from_edges(
        5,
        [
            Edge::new(0, 1),
            Edge::new(1, 2),
            Edge::new(2, 0),
            Edge::new(3, 3),
        ],
    )
    .expect("valid graph");
    let snapshot = collect_edges(&graph);

    let res = resolve_cycles(&graph).expect("repair succeeds");
    assert_eq!(res.removed_edges(), &[Edge::new(2, 0), Edge::new(3, 3)]);
    assert_repair_invariants(&graph, &snapshot);
}

#[test]
fn reference_graph1_simple_50_repair_and_dag() {
    let graph = load_fixture_graph("graph1_simple_50.txt");
    let snapshot = collect_edges(&graph);

    let ref_path = repo_root().join("verification/reference/graph1_simple_50.json");
    let json = fs::read_to_string(&ref_path).expect("read graph1 reference");
    let expected_removed: Vec<Edge> = parse_json_nested_usize_arrays(&json, "removed_edges")
        .into_iter()
        .map(|pair| {
            assert_eq!(pair.len(), 2);
            Edge::new(pair[0], pair[1])
        })
        .collect();
    assert_eq!(expected_removed.len(), 5);

    let res = resolve_cycles(&graph).expect("repair graph1");
    assert_eq!(res.removed_edges(), expected_removed.as_slice());
    assert_repair_invariants(&graph, &snapshot);
}

#[test]
fn reference_graph2_complex_300_repair_and_dag() {
    let graph = load_fixture_graph("graph2_complex_300.txt");
    let snapshot = collect_edges(&graph);

    let ref_path = repo_root().join("verification/reference/graph2_complex_300.json");
    let json = fs::read_to_string(&ref_path).expect("read graph2 reference");
    let expected_removed: Vec<Edge> = parse_json_nested_usize_arrays(&json, "removed_edges")
        .into_iter()
        .map(|pair| {
            assert_eq!(pair.len(), 2);
            Edge::new(pair[0], pair[1])
        })
        .collect();
    assert_eq!(expected_removed.len(), 21);

    let res = resolve_cycles(&graph).expect("repair graph2");
    assert_eq!(res.removed_edges(), expected_removed.as_slice());
    assert_repair_invariants(&graph, &snapshot);
}

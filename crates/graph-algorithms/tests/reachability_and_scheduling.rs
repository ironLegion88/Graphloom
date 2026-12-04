use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::path::PathBuf;

use graph_algorithms::{
    AnalysisError, Dag, RefreshSchedule, reachable_from, refresh_schedule, resolve_cycles,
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

fn extract_json_array_slice<'a>(json: &'a str, key: &str) -> &'a str {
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
    &rest[1..end_idx.expect("unclosed JSON array")]
}

fn parse_json_nested_usize_arrays(json: &str, key: &str) -> Vec<Vec<usize>> {
    let slice = extract_json_array_slice(json, key);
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

fn parse_json_schedules(json: &str) -> Vec<(usize, Vec<Vec<usize>>)> {
    let slice = extract_json_array_slice(json, "schedules");
    let mut schedules = Vec::new();
    let mut pos = 0usize;

    while let Some(rel_obj_start) = slice[pos..].find('{') {
        let obj_start = pos + rel_obj_start;
        let mut brace_depth = 0usize;
        let mut obj_end = None;
        for (idx, ch) in slice[obj_start..].char_indices() {
            match ch {
                '{' => brace_depth += 1,
                '}' => {
                    brace_depth -= 1;
                    if brace_depth == 0 {
                        obj_end = Some(obj_start + idx);
                        break;
                    }
                }
                _ => {}
            }
        }
        let obj_end = obj_end.expect("unclosed schedule object");
        let obj = &slice[obj_start..=obj_end];

        let src_key = "\"source\":";
        let src_pos = obj.find(src_key).expect("missing source key") + src_key.len();
        let src_str: String = obj[src_pos..]
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let source: usize = src_str.parse().expect("valid source id");
        let batches = parse_json_nested_usize_arrays(obj, "batches");
        schedules.push((source, batches));

        pos = obj_end + 1;
    }

    schedules
}

/// Independent BFS reachability oracle (excludes `source`, sorted ascending).
fn bfs_reachable_from(graph: &impl Digraph, source: NodeId) -> Vec<NodeId> {
    let n = graph.node_count();
    let mut visited = vec![false; n];
    let mut queue = VecDeque::new();
    visited[source] = true;
    queue.push_back(source);

    while let Some(u) = queue.pop_front() {
        for &v in graph.neighbors(u).expect("valid node") {
            if !visited[v] {
                visited[v] = true;
                queue.push_back(v);
            }
        }
    }

    (0..n).filter(|&id| visited[id] && id != source).collect()
}

/// Independent affected-frontier batched Kahn oracle (D25-C).
fn kahn_affected_frontier_schedule(dag: &Dag, source: NodeId) -> Vec<Vec<NodeId>> {
    let graph = dag.graph();
    let n = graph.node_count();
    let reachable = bfs_reachable_from(graph, source);
    let mut affected = vec![false; n];
    for &v in &reachable {
        affected[v] = true;
    }

    let mut affected_indegree = vec![0usize; n];
    for &u in &reachable {
        for &v in graph.neighbors(u).expect("valid node") {
            if affected[v] {
                affected_indegree[v] += 1;
            }
        }
    }

    let mut frontier = Vec::new();
    for &v in graph.neighbors(source).expect("valid source") {
        if affected[v] && affected_indegree[v] == 0 {
            frontier.push(v);
        }
    }
    frontier.sort_unstable();
    frontier.dedup();

    let mut batches = Vec::new();
    while !frontier.is_empty() {
        let mut next_frontier = Vec::new();
        for &u in &frontier {
            for &v in graph.neighbors(u).expect("valid node") {
                if affected[v] {
                    affected_indegree[v] -= 1;
                    if affected_indegree[v] == 0 {
                        next_frontier.push(v);
                    }
                }
            }
        }
        next_frontier.sort_unstable();
        batches.push(frontier);
        frontier = next_frontier;
    }

    batches
}

fn assert_schedule_invariants(dag: &Dag, source: NodeId, schedule: &RefreshSchedule) {
    assert_eq!(schedule.source(), source);
    let graph = dag.graph();
    let n = graph.node_count();
    let expected_reachable = bfs_reachable_from(graph, source);

    let mut round_of: Vec<Option<usize>> = vec![None; n];
    round_of[source] = Some(0);
    let mut scheduled = Vec::new();

    for (idx, batch) in schedule.batches().iter().enumerate() {
        assert!(!batch.is_empty(), "empty batch at index {idx}");
        assert!(
            batch.windows(2).all(|w| w[0] < w[1]),
            "batch {idx} not strictly ascending: {batch:?}"
        );
        for &node in batch {
            assert_ne!(node, source, "source {source} scheduled in batch {idx}");
            assert!(
                round_of[node].is_none(),
                "node {node} scheduled more than once"
            );
            round_of[node] = Some(idx + 1);
            scheduled.push(node);
        }
    }

    scheduled.sort_unstable();
    assert_eq!(
        scheduled, expected_reachable,
        "scheduled set mismatch for source {source}"
    );

    // Precedence: every edge u -> v among reachable nodes has round(u) < round(v).
    let mut reachable_set: BTreeSet<NodeId> = expected_reachable.iter().copied().collect();
    reachable_set.insert(source);
    for &u in &reachable_set {
        let ru = round_of[u].expect("reachable node has round");
        for &v in graph.neighbors(u).expect("valid node") {
            let rv = round_of[v].expect("successor of reachable node is reachable");
            assert!(
                ru < rv,
                "precedence violated on edge {u} -> {v}: round({u})={ru} >= round({v})={rv}"
            );
        }
    }

    // Earliest round property: every node at round r >= 1 has a reachable
    // predecessor at round r - 1.
    for &v in &expected_reachable {
        let rv = round_of[v].expect("scheduled");
        let has_tight_pred = reachable_set.iter().any(|&u| {
            round_of[u] == Some(rv - 1) && graph.neighbors(u).expect("valid").contains(&v)
        });
        assert!(
            has_tight_pred,
            "node {v} at round {rv} lacks a predecessor at round {}",
            rv - 1
        );
    }

    // Equivalence with independent Kahn affected-frontier reference.
    assert_eq!(
        schedule.batches(),
        kahn_affected_frontier_schedule(dag, source).as_slice(),
        "schedule mismatch against Kahn affected-frontier for source {source}"
    );
}

#[test]
fn invalid_source_returns_error_including_empty_graph() {
    let empty = Graph::new(0);
    assert_eq!(
        reachable_from(&empty, 0),
        Err(AnalysisError::InvalidSource {
            source: 0,
            node_count: 0,
        })
    );
    let empty_dag = Dag::try_new(empty).expect("empty graph is a DAG");
    assert_eq!(
        refresh_schedule(&empty_dag, 0),
        Err(AnalysisError::InvalidSource {
            source: 0,
            node_count: 0,
        })
    );

    let g = Graph::from_edges(3, [Edge::new(0, 1)]).expect("valid graph");
    assert_eq!(
        reachable_from(&g, 3),
        Err(AnalysisError::InvalidSource {
            source: 3,
            node_count: 3,
        })
    );
    let dag = Dag::try_new(g).expect("valid DAG");
    assert_eq!(
        refresh_schedule(&dag, 5),
        Err(AnalysisError::InvalidSource {
            source: 5,
            node_count: 3,
        })
    );
}

#[test]
fn cycle_traversal_excludes_source_even_with_self_loop_or_back_edge() {
    // 0 -> 0 (self-loop), 0 -> 1 -> 2 -> 0 (cycle back to source), 2 -> 3, 4 isolated.
    let g = Graph::from_edges(
        5,
        [
            Edge::new(0, 0),
            Edge::new(0, 1),
            Edge::new(1, 2),
            Edge::new(2, 0),
            Edge::new(2, 3),
        ],
    )
    .expect("valid graph");

    assert_eq!(reachable_from(&g, 0).expect("valid source"), vec![1, 2, 3]);
    assert_eq!(reachable_from(&g, 1).expect("valid source"), vec![0, 2, 3]);
    assert_eq!(reachable_from(&g, 2).expect("valid source"), vec![0, 1, 3]);
    assert_eq!(
        reachable_from(&g, 3).expect("valid source"),
        Vec::<usize>::new()
    );
    assert_eq!(
        reachable_from(&g, 4).expect("valid source"),
        Vec::<usize>::new()
    );

    // Self-loop only node: 0 -> 0.
    let self_loop = Graph::from_edges(2, [Edge::new(0, 0)]).expect("valid graph");
    assert_eq!(
        reachable_from(&self_loop, 0).expect("valid source"),
        Vec::<usize>::new()
    );
}

#[test]
fn assignment_five_node_example_matches_expected_reachability_and_schedules() {
    let g = Graph::from_edges(
        5,
        [
            Edge::new(0, 1),
            Edge::new(1, 2),
            Edge::new(2, 0),
            Edge::new(3, 3),
        ],
    )
    .expect("valid graph");

    assert_eq!(reachable_from(&g, 0).expect("0"), vec![1, 2]);
    assert_eq!(reachable_from(&g, 1).expect("1"), vec![0, 2]);
    assert_eq!(reachable_from(&g, 2).expect("2"), vec![0, 1]);
    assert_eq!(reachable_from(&g, 3).expect("3"), Vec::<usize>::new());
    assert_eq!(reachable_from(&g, 4).expect("4"), Vec::<usize>::new());

    let resolution = resolve_cycles(&g).expect("repair succeeds");
    let dag = resolution.dag();
    assert_eq!(
        refresh_schedule(dag, 0).expect("0").batches(),
        &[vec![1], vec![2]]
    );
    assert_eq!(refresh_schedule(dag, 1).expect("1").batches(), &[vec![2]]);
    for src in [2, 3, 4] {
        assert!(
            refresh_schedule(dag, src)
                .expect("src")
                .batches()
                .is_empty()
        );
    }
    for src in 0..5 {
        let sched = refresh_schedule(dag, src).expect("valid");
        assert_schedule_invariants(dag, src, &sched);
    }
}

#[test]
fn unaffected_predecessor_does_not_block_and_shortcut_uses_longest_path() {
    // Unaffected predecessor: 0 -> 2, 1 -> 2. Scheduling from 0 should run [2] in round 1.
    let unaffected = Graph::from_edges(3, [Edge::new(0, 2), Edge::new(1, 2)]).expect("valid");
    let dag = Dag::try_new(unaffected).expect("DAG");
    let sched0 = refresh_schedule(&dag, 0).expect("0");
    assert_eq!(sched0.batches(), &[vec![2]]);
    assert_schedule_invariants(&dag, 0, &sched0);

    // Shortcut triangle: 0 -> 1, 0 -> 2, 1 -> 2 => [[1], [2]].
    let triangle =
        Graph::from_edges(3, [Edge::new(0, 1), Edge::new(0, 2), Edge::new(1, 2)]).expect("valid");
    let tri_dag = Dag::try_new(triangle).expect("DAG");
    let tri_sched = refresh_schedule(&tri_dag, 0).expect("0");
    assert_eq!(tri_sched.batches(), &[vec![1], vec![2]]);
    assert_schedule_invariants(&tri_dag, 0, &tri_sched);

    // Diamond with shortcut: 0 -> 1, 0 -> 2, 0 -> 3, 1 -> 3, 2 -> 3 => [[1, 2], [3]].
    let diamond = Graph::from_edges(
        4,
        [
            Edge::new(0, 1),
            Edge::new(0, 2),
            Edge::new(0, 3),
            Edge::new(1, 3),
            Edge::new(2, 3),
        ],
    )
    .expect("valid");
    let dia_dag = Dag::try_new(diamond).expect("DAG");
    let dia_sched = refresh_schedule(&dia_dag, 0).expect("0");
    assert_eq!(dia_sched.batches(), &[vec![1, 2], vec![3]]);
    assert_schedule_invariants(&dia_dag, 0, &dia_sched);
}

#[test]
fn wide_deep_isolate_and_sink_dags() {
    // Wide star: 0 -> 1..=20.
    let wide_edges: Vec<Edge> = (1..=20).map(|v| Edge::new(0, v)).collect();
    let wide_dag = Dag::try_new(Graph::from_edges(21, wide_edges).expect("valid")).expect("DAG");
    let wide_sched = refresh_schedule(&wide_dag, 0).expect("0");
    let expected_wide: Vec<NodeId> = (1..=20).collect();
    assert_eq!(wide_sched.batches(), &[expected_wide]);
    assert_schedule_invariants(&wide_dag, 0, &wide_sched);

    // Deep chain: 0 -> 1 -> 2 -> ... -> 20.
    let deep_edges: Vec<Edge> = (0..20).map(|u| Edge::new(u, u + 1)).collect();
    let deep_dag = Dag::try_new(Graph::from_edges(21, deep_edges).expect("valid")).expect("DAG");
    let deep_sched = refresh_schedule(&deep_dag, 0).expect("0");
    let expected_deep: Vec<Vec<NodeId>> = (1..=20).map(|v| vec![v]).collect();
    assert_eq!(deep_sched.batches(), expected_deep.as_slice());
    assert_schedule_invariants(&deep_dag, 0, &deep_sched);

    // Sink (node 20) and isolate (node 21).
    let with_isolate =
        Dag::try_new(Graph::from_edges(22, (0..20).map(|u| Edge::new(u, u + 1))).expect("valid"))
            .expect("DAG");
    for src in [20, 21] {
        assert!(
            reachable_from(with_isolate.graph(), src)
                .expect("valid")
                .is_empty()
        );
        let sched = refresh_schedule(&with_isolate, src).expect("valid");
        assert!(sched.batches().is_empty());
        assert_schedule_invariants(&with_isolate, src, &sched);
    }
}

#[test]
fn seeded_random_dags_match_bfs_and_kahn_oracles() {
    let mut state = 0x5EED_1234_ABCD_5678u64;
    let mut next_u64 = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };

    for trial in 0..25 {
        let n = 12 + (trial % 15);
        let mut edges = Vec::new();
        for u in 0..n {
            for v in (u + 1)..n {
                if next_u64() % 4 == 0 {
                    edges.push(Edge::new(u, v));
                }
            }
        }
        let dag = Dag::try_new(Graph::from_edges(n, edges).expect("valid")).expect("DAG");
        for src in 0..n {
            let reach = reachable_from(dag.graph(), src).expect("valid");
            assert_eq!(reach, bfs_reachable_from(dag.graph(), src));
            let sched = refresh_schedule(&dag, src).expect("valid");
            assert_schedule_invariants(&dag, src, &sched);
        }
    }
}

fn verify_fixture_against_reference(graph_file: &str, ref_file: &str) {
    let graph = load_fixture_graph(graph_file);
    let ref_path = repo_root().join(ref_file);
    let json = fs::read_to_string(&ref_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", ref_path.display()));

    let expected_orig_reach = parse_json_nested_usize_arrays(&json, "original_reachability");
    let expected_res_reach = parse_json_nested_usize_arrays(&json, "resolved_reachability");
    let expected_schedules = parse_json_schedules(&json);

    let n = graph.node_count();
    assert_eq!(expected_orig_reach.len(), n);
    assert_eq!(expected_res_reach.len(), n);
    assert_eq!(expected_schedules.len(), n);

    let resolution = resolve_cycles(&graph).expect("repair succeeds");
    let dag = resolution.dag();

    for src in 0..n {
        let orig = reachable_from(&graph, src).expect("valid source");
        assert_eq!(
            orig, expected_orig_reach[src],
            "original reachability mismatch for {graph_file} source {src}"
        );
        assert_eq!(orig, bfs_reachable_from(&graph, src));

        let res = reachable_from(dag.graph(), src).expect("valid source");
        assert_eq!(
            res, expected_res_reach[src],
            "resolved reachability mismatch for {graph_file} source {src}"
        );

        let sched = refresh_schedule(dag, src).expect("valid source");
        let (ref_src, ref_batches) = &expected_schedules[src];
        assert_eq!(*ref_src, src);
        assert_eq!(
            sched.batches(),
            ref_batches.as_slice(),
            "schedule mismatch for {graph_file} source {src}"
        );
        assert_schedule_invariants(dag, src, &sched);
    }
}

#[test]
fn graph1_simple_50_matches_reference_reachability_and_schedules() {
    verify_fixture_against_reference(
        "graph1_simple_50.txt",
        "verification/reference/graph1_simple_50.json",
    );
}

#[test]
fn graph2_complex_300_matches_reference_reachability_and_schedules() {
    verify_fixture_against_reference(
        "graph2_complex_300.txt",
        "verification/reference/graph2_complex_300.json",
    );
}

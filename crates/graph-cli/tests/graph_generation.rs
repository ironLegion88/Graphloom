#[path = "../examples/generator/mod.rs"]
mod generator;

use std::path::PathBuf;

use generator::{
    GenerationError, SelfLoopPolicy, chain_dag, disjoint_rings, layered_dag, max_dag_edges,
    max_directed_edges, random_dag, random_directed_graph, star_dag, structured_mixed_graph,
    targeted_overlapping_cycles, write_graph_text,
};
use graph_algorithms::{
    Dag, enumerate_cycles, has_cycle, resolve_cycles, strongly_connected_components,
    topological_order,
};
use graph_cli::{load_graph, parse_graph};
use graph_core::Graph;

fn assert_graphs_equal(a: &Graph, b: &Graph) {
    assert_eq!(a.node_count(), b.node_count());
    assert_eq!(a.edge_count(), b.edge_count());
    for u in 0..a.node_count() {
        assert_eq!(a.neighbors(u), b.neighbors(u), "mismatch at node {u}");
    }
}

fn generated_data_path(filename: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("data")
        .join("generated")
        .join(filename)
}

#[test]
fn structured_mixed_graph_meets_size_and_structural_properties() {
    let graph = structured_mixed_graph().expect("structured_mixed_graph should succeed");
    assert_eq!(graph.node_count(), 56);
    assert_eq!(graph.edge_count(), 60);
    assert!(graph.node_count() >= 50);
    assert!(graph.edge_count() >= 40);

    // Must contain cycles (overlapping cycles + self-loop + 2-cycle + 3-cycle)
    assert!(has_cycle(&graph));
    let cycles = enumerate_cycles(&graph);
    assert!(
        cycles.len() >= 5,
        "expected multiple cycles in structured mixed graph, found {}",
        cycles.len()
    );

    // Self-loop at node 28
    assert_eq!(graph.has_edge(28, 28), Ok(true));

    // Isolates 52..56 have zero out-degree and zero in-degree
    for iso in 52..56 {
        assert_eq!(graph.neighbors(iso), Some(&[][..]));
        for u in 0..graph.node_count() {
            assert_eq!(graph.has_edge(u, iso), Ok(false));
        }
    }

    // Repair produces a valid DAG preserving all 56 nodes
    let resolution = resolve_cycles(&graph).expect("repair should succeed");
    assert_eq!(resolution.dag().graph().node_count(), 56);
    assert!(!has_cycle(resolution.dag().graph()));
    assert!(!resolution.removed_edges().is_empty());

    // Text round-trip through parse_graph
    let mut buf = Vec::new();
    write_graph_text(&mut buf, &graph).expect("serialize should succeed");
    let parsed = parse_graph(buf.as_slice()).expect("round-trip parse should succeed");
    assert_graphs_equal(&graph, &parsed);
}

#[test]
fn structured_family_helpers_have_expected_properties() {
    let chain = chain_dag(12).expect("chain_dag");
    assert_eq!(chain.node_count(), 12);
    assert_eq!(chain.edge_count(), 11);
    assert!(!has_cycle(&chain));
    assert_eq!(
        topological_order(&chain).expect("topo"),
        (0..12).collect::<Vec<_>>()
    );

    let star = star_dag(8).expect("star_dag");
    assert_eq!(star.node_count(), 8);
    assert_eq!(star.edge_count(), 7);
    assert!(!has_cycle(&star));
    assert_eq!(star.neighbors(0), Some(&[1, 2, 3, 4, 5, 6, 7][..]));

    let layered = layered_dag(&[2, 3, 2]).expect("layered_dag");
    assert_eq!(layered.node_count(), 7);
    assert_eq!(layered.edge_count(), 2 * 3 + 3 * 2);
    assert!(!has_cycle(&layered));
    assert!(Dag::try_new(layered).is_ok());

    let rings = disjoint_rings(&[1, 3, 4]).expect("disjoint_rings");
    assert_eq!(rings.node_count(), 8);
    assert_eq!(rings.edge_count(), 8);
    assert!(has_cycle(&rings));
    assert_eq!(enumerate_cycles(&rings).len(), 3);
    assert_eq!(strongly_connected_components(&rings).len(), 3);
}

#[test]
fn random_directed_graph_is_deterministic_and_respects_self_loop_policy() {
    let g1 = random_directed_graph(50, 50, SelfLoopPolicy::Allow, 42).expect("g1");
    let g2 = random_directed_graph(50, 50, SelfLoopPolicy::Allow, 42).expect("g2");
    assert_graphs_equal(&g1, &g2);
    assert_eq!(g1.node_count(), 50);
    assert_eq!(g1.edge_count(), 50);

    let g_other_seed = random_directed_graph(50, 50, SelfLoopPolicy::Allow, 43).expect("other");
    let differs = (0..50).any(|u| g1.neighbors(u) != g_other_seed.neighbors(u));
    assert!(differs, "different seeds should produce different graphs");

    for seed in 0..10 {
        let no_loops =
            random_directed_graph(20, 120, SelfLoopPolicy::Forbid, seed).expect("no_loops");
        assert_eq!(no_loops.node_count(), 20);
        assert_eq!(no_loops.edge_count(), 120);
        for u in 0..20 {
            assert_eq!(no_loops.has_edge(u, u), Ok(false));
        }
    }
}

#[test]
fn dense_saturation_completes_without_unbounded_rejection() {
    // 100% saturated directed graph with self-loops: N*N = 625
    let full_with_loops =
        random_directed_graph(25, 625, SelfLoopPolicy::Allow, 99).expect("full with loops");
    assert_eq!(full_with_loops.node_count(), 25);
    assert_eq!(full_with_loops.edge_count(), 625);
    for u in 0..25 {
        assert_eq!(full_with_loops.neighbors(u).map(<[usize]>::len), Some(25));
    }

    // 100% saturated directed graph without self-loops: N*(N-1) = 600
    let full_no_loops =
        random_directed_graph(25, 600, SelfLoopPolicy::Forbid, 99).expect("full no loops");
    assert_eq!(full_no_loops.node_count(), 25);
    assert_eq!(full_no_loops.edge_count(), 600);
    for u in 0..25 {
        assert_eq!(full_no_loops.has_edge(u, u), Ok(false));
        assert_eq!(full_no_loops.neighbors(u).map(<[usize]>::len), Some(24));
    }

    // 100% saturated DAG: N*(N-1)/2 = 435
    let full_dag = random_dag(30, 435, 99).expect("full dag");
    assert_eq!(full_dag.node_count(), 30);
    assert_eq!(full_dag.edge_count(), 435);
    assert!(!has_cycle(&full_dag));
    assert!(Dag::try_new(full_dag).is_ok());
}

#[test]
fn random_dag_is_always_acyclic_and_reproducible() {
    for seed in 10..20 {
        let dag = random_dag(40, 90, seed).expect("random_dag");
        assert_eq!(dag.node_count(), 40);
        assert_eq!(dag.edge_count(), 90);
        assert!(!has_cycle(&dag));
        assert!(topological_order(&dag).is_ok());
        for u in 0..40 {
            assert_eq!(dag.has_edge(u, u), Ok(false));
        }
    }

    let d1 = random_dag(50, 65, 43).expect("d1");
    let d2 = random_dag(50, 65, 43).expect("d2");
    assert_graphs_equal(&d1, &d2);
}

#[test]
fn empty_and_impossible_edge_counts_are_handled_cleanly() {
    let empty_dir = random_directed_graph(0, 0, SelfLoopPolicy::Allow, 1).expect("0,0");
    assert_eq!(empty_dir.node_count(), 0);
    assert_eq!(empty_dir.edge_count(), 0);

    let empty_dag = random_dag(0, 0, 1).expect("dag 0,0");
    assert_eq!(empty_dag.node_count(), 0);
    assert_eq!(empty_dag.edge_count(), 0);

    let zero_edges = random_directed_graph(10, 0, SelfLoopPolicy::Forbid, 1).expect("10,0");
    assert_eq!(zero_edges.node_count(), 10);
    assert_eq!(zero_edges.edge_count(), 0);

    assert_eq!(
        random_directed_graph(0, 1, SelfLoopPolicy::Allow, 1).unwrap_err(),
        GenerationError::TooManyEdges {
            node_count: 0,
            requested_edges: 1,
            max_edges: 0,
        }
    );
    assert_eq!(
        random_directed_graph(1, 1, SelfLoopPolicy::Forbid, 1).unwrap_err(),
        GenerationError::TooManyEdges {
            node_count: 1,
            requested_edges: 1,
            max_edges: 0,
        }
    );
    assert_eq!(
        random_directed_graph(1, 2, SelfLoopPolicy::Allow, 1).unwrap_err(),
        GenerationError::TooManyEdges {
            node_count: 1,
            requested_edges: 2,
            max_edges: 1,
        }
    );
    assert_eq!(
        random_directed_graph(5, 26, SelfLoopPolicy::Allow, 1).unwrap_err(),
        GenerationError::TooManyEdges {
            node_count: 5,
            requested_edges: 26,
            max_edges: 25,
        }
    );
    assert_eq!(
        random_directed_graph(5, 21, SelfLoopPolicy::Forbid, 1).unwrap_err(),
        GenerationError::TooManyEdges {
            node_count: 5,
            requested_edges: 21,
            max_edges: 20,
        }
    );
    assert_eq!(
        random_dag(5, 11, 1).unwrap_err(),
        GenerationError::TooManyEdges {
            node_count: 5,
            requested_edges: 11,
            max_edges: 10,
        }
    );
    assert_eq!(max_directed_edges(0, SelfLoopPolicy::Allow), Ok(0));
    assert_eq!(max_directed_edges(1, SelfLoopPolicy::Forbid), Ok(0));
    assert_eq!(max_dag_edges(1), Ok(0));
}

#[test]
fn saved_generated_files_parse_and_match_specifications() {
    let structured = load_graph(generated_data_path("structured_mixed_56.txt"))
        .expect("load structured_mixed_56.txt");
    assert_eq!(structured.node_count(), 56);
    assert_eq!(structured.edge_count(), 60);
    assert!(has_cycle(&structured));
    assert_graphs_equal(
        &structured,
        &structured_mixed_graph().expect("structured_mixed_graph"),
    );

    let rand_digraph = load_graph(generated_data_path("random_digraph_50_50_seed42.txt"))
        .expect("load random_digraph_50_50_seed42.txt");
    assert_eq!(rand_digraph.node_count(), 50);
    assert_eq!(rand_digraph.edge_count(), 50);
    assert_graphs_equal(
        &rand_digraph,
        &random_directed_graph(50, 50, SelfLoopPolicy::Allow, 42).expect("seed 42"),
    );

    let rand_dag_50 = load_graph(generated_data_path("random_dag_50_65_seed43.txt"))
        .expect("load random_dag_50_65_seed43.txt");
    assert_eq!(rand_dag_50.node_count(), 50);
    assert_eq!(rand_dag_50.edge_count(), 65);
    assert!(!has_cycle(&rand_dag_50));
    assert!(topological_order(&rand_dag_50).is_ok());
    assert_graphs_equal(&rand_dag_50, &random_dag(50, 65, 43).expect("seed 43"));

    let rand_dag_300 = load_graph(generated_data_path("random_dag_300_492_seed44.txt"))
        .expect("load random_dag_300_492_seed44.txt");
    assert_eq!(rand_dag_300.node_count(), 300);
    assert_eq!(rand_dag_300.edge_count(), 492);
    assert!(!has_cycle(&rand_dag_300));
    assert!(topological_order(&rand_dag_300).is_ok());
    assert_graphs_equal(&rand_dag_300, &random_dag(300, 492, 44).expect("seed 44"));

    let targeted = load_graph(generated_data_path("targeted_overlapping_cycles.txt"))
        .expect("load targeted_overlapping_cycles.txt");
    assert_eq!(targeted.node_count(), 10);
    assert_eq!(targeted.edge_count(), 13);
    assert!(has_cycle(&targeted));
    assert!(enumerate_cycles(&targeted).len() >= 5);
    assert_graphs_equal(&targeted, &targeted_overlapping_cycles().expect("targeted"));
}

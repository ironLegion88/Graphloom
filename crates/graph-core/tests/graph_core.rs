use std::collections::HashSet;
use std::error::Error;

use graph_core::{Digraph, Edge, Graph, GraphError, NodeId};

fn assert_graph_invariants(graph: &impl Digraph) {
    let n = graph.node_count();
    let mut total_edges = 0;

    for u in 0..n {
        let neighbors = graph
            .neighbors(u)
            .expect("valid node ID must return Some neighbor slice");
        total_edges += neighbors.len();
        for &v in neighbors {
            assert!(v < n, "neighbor {v} out of range for node_count {n}");
        }
        assert!(
            neighbors.windows(2).all(|w| w[0] < w[1]),
            "neighbors of {u} are not strictly ascending: {neighbors:?}"
        );
    }

    assert_eq!(graph.neighbors(n), None);
    assert_eq!(graph.neighbors(n.saturating_add(10)), None);
    assert_eq!(total_edges, graph.edge_count());
}

fn total_out_degree<G: Digraph>(graph: &G) -> usize {
    (0..graph.node_count())
        .map(|u| graph.neighbors(u).map_or(0, <[NodeId]>::len))
        .sum()
}

#[test]
fn empty_zero_node_graph() {
    let mut g = Graph::new(0);
    assert_eq!(g.node_count(), 0);
    assert_eq!(g.edge_count(), 0);
    assert_eq!(g.neighbors(0), None);
    assert_graph_invariants(&g);

    assert_eq!(
        g.has_edge(0, 0),
        Err(GraphError::InvalidEndpoint {
            node: 0,
            node_count: 0
        })
    );
    assert_eq!(
        g.add_edge(Edge::new(0, 0)),
        Err(GraphError::InvalidEndpoint {
            node: 0,
            node_count: 0
        })
    );
    assert_eq!(
        g.remove_edge(Edge::new(0, 0)),
        Err(GraphError::InvalidEndpoint {
            node: 0,
            node_count: 0
        })
    );

    let g2 = Graph::from_edges(0, []).expect("0-node empty edge list should succeed");
    assert_eq!(g2.node_count(), 0);
    assert_eq!(g2.edge_count(), 0);
    assert_graph_invariants(&g2);

    assert_eq!(
        Graph::from_edges(0, [Edge::new(0, 0)]).unwrap_err(),
        GraphError::InvalidEndpoint {
            node: 0,
            node_count: 0
        }
    );
}

#[test]
fn counts_with_isolates_reverse_edges_and_self_loops() {
    let edges = [
        Edge::new(0, 1),
        Edge::new(1, 0),
        Edge::new(1, 1),
        Edge::new(3, 3),
    ];
    let g = Graph::from_edges(5, edges).expect("valid graph with isolates and loops");
    assert_eq!(g.node_count(), 5);
    assert_eq!(g.edge_count(), 4);
    assert_eq!(g.neighbors(0), Some(&[1][..]));
    assert_eq!(g.neighbors(1), Some(&[0, 1][..]));
    assert_eq!(g.neighbors(2), Some(&[][..]));
    assert_eq!(g.neighbors(3), Some(&[3][..]));
    assert_eq!(g.neighbors(4), Some(&[][..]));
    assert_eq!(g.neighbors(5), None);
    assert_graph_invariants(&g);

    assert_eq!(g.has_edge(0, 1), Ok(true));
    assert_eq!(g.has_edge(1, 0), Ok(true));
    assert_eq!(g.has_edge(1, 1), Ok(true));
    assert_eq!(g.has_edge(3, 3), Ok(true));
    assert_eq!(g.has_edge(0, 2), Ok(false));
    assert_eq!(g.has_edge(2, 4), Ok(false));
}

#[test]
fn bulk_duplicate_rejection_vs_add_edge_noop() {
    // Unsorted duplicate in bulk construction
    let err = Graph::from_edges(3, [Edge::new(0, 2), Edge::new(0, 1), Edge::new(0, 2)])
        .expect_err("bulk duplicate must be rejected");
    assert_eq!(
        err,
        GraphError::DuplicateEdge {
            edge: Edge::new(0, 2)
        }
    );

    // Already monotonic list with duplicate in bulk construction
    let err_mono = Graph::from_edges(3, [Edge::new(1, 0), Edge::new(1, 2), Edge::new(1, 2)])
        .expect_err("monotonic bulk duplicate must be rejected");
    assert_eq!(
        err_mono,
        GraphError::DuplicateEdge {
            edge: Edge::new(1, 2)
        }
    );

    // Duplicate self-loop in bulk construction
    let err_loop = Graph::from_edges(2, [Edge::new(1, 1), Edge::new(1, 1)])
        .expect_err("duplicate self-loop must be rejected");
    assert_eq!(
        err_loop,
        GraphError::DuplicateEdge {
            edge: Edge::new(1, 1)
        }
    );

    // add_edge on existing edge is a no-op returning Ok(false)
    let mut g = Graph::from_edges(3, [Edge::new(0, 1), Edge::new(0, 2)]).unwrap();
    assert_eq!(g.edge_count(), 2);
    assert_eq!(g.add_edge(Edge::new(0, 1)), Ok(false));
    assert_eq!(g.edge_count(), 2);
    assert_eq!(g.neighbors(0), Some(&[1, 2][..]));
    assert_graph_invariants(&g);
}

#[test]
fn sorted_neighbors_after_unsorted_input_and_mutations() {
    let mut g = Graph::from_edges(
        4,
        [
            Edge::new(0, 3),
            Edge::new(0, 1),
            Edge::new(0, 2),
            Edge::new(2, 3),
            Edge::new(2, 0),
        ],
    )
    .unwrap();
    assert_eq!(g.neighbors(0), Some(&[1, 2, 3][..]));
    assert_eq!(g.neighbors(2), Some(&[0, 3][..]));
    assert_graph_invariants(&g);

    // Insert out-of-order edges and verify sorted invariant + edge_count
    assert_eq!(g.add_edge(Edge::new(0, 0)), Ok(true));
    assert_eq!(g.add_edge(Edge::new(2, 1)), Ok(true));
    assert_eq!(g.add_edge(Edge::new(2, 2)), Ok(true));
    assert_eq!(g.neighbors(0), Some(&[0, 1, 2, 3][..]));
    assert_eq!(g.neighbors(2), Some(&[0, 1, 2, 3][..]));
    assert_eq!(g.edge_count(), 8);
    assert_graph_invariants(&g);

    // Remove existing and missing edges
    assert_eq!(g.remove_edge(Edge::new(0, 2)), Ok(true));
    assert_eq!(g.remove_edge(Edge::new(0, 2)), Ok(false));
    assert_eq!(g.remove_edge(Edge::new(1, 3)), Ok(false));
    assert_eq!(g.neighbors(0), Some(&[0, 1, 3][..]));
    assert_eq!(g.edge_count(), 7);
    assert_graph_invariants(&g);
}

#[test]
fn invalid_endpoint_errors_and_no_mutation_on_error() {
    let mut g = Graph::from_edges(3, [Edge::new(0, 1)]).unwrap();

    assert_eq!(
        Graph::from_edges(3, [Edge::new(3, 0)]).unwrap_err(),
        GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        }
    );
    assert_eq!(
        Graph::from_edges(3, [Edge::new(0, 4)]).unwrap_err(),
        GraphError::InvalidEndpoint {
            node: 4,
            node_count: 3
        }
    );

    assert_eq!(
        g.has_edge(3, 0),
        Err(GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        })
    );
    assert_eq!(
        g.has_edge(0, 3),
        Err(GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        })
    );
    assert_eq!(
        g.add_edge(Edge::new(3, 1)),
        Err(GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        })
    );
    assert_eq!(
        g.add_edge(Edge::new(1, 3)),
        Err(GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        })
    );
    assert_eq!(
        g.remove_edge(Edge::new(3, 1)),
        Err(GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        })
    );
    assert_eq!(
        g.remove_edge(Edge::new(1, 3)),
        Err(GraphError::InvalidEndpoint {
            node: 3,
            node_count: 3
        })
    );

    assert_eq!(g.edge_count(), 1);
    assert_eq!(g.neighbors(0), Some(&[1][..]));
    assert_eq!(g.neighbors(3), None);
    assert_graph_invariants(&g);
}

#[test]
fn clone_independence() {
    let original = Graph::from_edges(3, [Edge::new(0, 1), Edge::new(1, 2)]).unwrap();
    let mut cloned = original.clone();

    assert_eq!(cloned.add_edge(Edge::new(2, 0)), Ok(true));
    assert_eq!(cloned.remove_edge(Edge::new(0, 1)), Ok(true));

    assert_eq!(original.edge_count(), 2);
    assert_eq!(original.neighbors(0), Some(&[1][..]));
    assert_eq!(original.neighbors(2), Some(&[][..]));

    assert_eq!(cloned.edge_count(), 2);
    assert_eq!(cloned.neighbors(0), Some(&[][..]));
    assert_eq!(cloned.neighbors(2), Some(&[0][..]));

    assert_graph_invariants(&original);
    assert_graph_invariants(&cloned);
}

#[test]
fn digraph_trait_usage_and_bounds() {
    struct TinyDigraph {
        adj: Vec<Vec<NodeId>>,
    }

    impl Digraph for TinyDigraph {
        fn node_count(&self) -> usize {
            self.adj.len()
        }

        fn edge_count(&self) -> usize {
            self.adj.iter().map(Vec::len).sum()
        }

        fn neighbors(&self, node: NodeId) -> Option<&[NodeId]> {
            self.adj.get(node).map(Vec::as_slice)
        }
    }

    let g = Graph::from_edges(4, [Edge::new(0, 2), Edge::new(0, 1), Edge::new(2, 3)]).unwrap();
    let tiny = TinyDigraph {
        adj: vec![vec![1, 2], vec![], vec![3], vec![]],
    };

    assert_eq!(total_out_degree(&g), 3);
    assert_eq!(total_out_degree(&tiny), 3);
    assert_graph_invariants(&g);
    assert_graph_invariants(&tiny);
}

#[test]
fn edge_value_and_error_traits() {
    let e1 = Edge::new(1, 2);
    let e2 = e1; // Copy
    assert_eq!(e1, e2);

    let mut set = HashSet::new();
    set.insert(e1);
    assert!(set.contains(&Edge { from: 1, to: 2 }));
    assert!(Edge::new(0, 5) < Edge::new(1, 0));

    let err = GraphError::InvalidEndpoint {
        node: 5,
        node_count: 4,
    };
    assert!(err.source().is_none());
    assert!(err.to_string().contains("5"));
    assert!(err.to_string().contains("4"));

    let dup_err = GraphError::DuplicateEdge { edge: e1 };
    assert!(dup_err.to_string().contains("1 -> 2"));
    assert!(!GraphError::EdgeCountOverflow.to_string().is_empty());
    assert!(!GraphError::AllocationFailed.to_string().is_empty());
}

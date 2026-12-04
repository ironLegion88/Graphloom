//! Deterministic global DFS back-edge cycle repair.

use graph_core::{Edge, Graph, NodeId};

use crate::dag::Dag;
use crate::error::AnalysisError;

/// Result of repairing a directed graph into an acyclic [`Dag`] by removing
/// all DFS back edges.
#[derive(Debug, Clone)]
pub struct CycleResolution {
    dag: Dag,
    removed_edges: Vec<Edge>,
}

impl CycleResolution {
    /// Returns the repaired, validated [`Dag`].
    #[must_use]
    pub fn dag(&self) -> &Dag {
        &self.dag
    }

    /// Returns the removed back edges sorted lexicographically by `(from, to)`.
    #[must_use]
    pub fn removed_edges(&self) -> &[Edge] {
        &self.removed_edges
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VisitState {
    White,
    Gray,
    Black,
}

/// Repairs `graph` into a validated [`Dag`] by running a deterministic
/// three-color DFS over the immutable original graph and removing every
/// classified back edge.
///
/// Roots are visited in ascending vertex ID order (`0..graph.node_count()`),
/// and outgoing neighbors are examined in ascending order. Any edge `u -> v`
/// where `v` is currently `Gray` (an active DFS ancestor, including self-loops
/// `u -> u`) is recorded in `removed_edges` and omitted from the reconstructed
/// graph; all tree, forward, and cross edges are retained. The original
/// `graph` is left unmodified and a separate [`Dag`] is constructed even when
/// `graph` is already acyclic.
///
/// # Semantic Losses
/// - This repair is **not** a minimum feedback arc set and is dependent on the
///   deterministic ascending DFS traversal order.
/// - Removing back edges breaks mutual reachability within nontrivial strongly
///   connected components and may also disconnect downstream reachability for
///   vertices whose paths relied on a removed edge.
/// - Schedules computed on the repaired [`Dag`] reflect the repaired graph, not
///   all original cyclic dependencies.
///
/// # Errors
/// - [`AnalysisError::Graph`] if reconstructing the repaired graph fails.
/// - [`AnalysisError::CyclicGraph`] or [`AnalysisError::InternalInvariant`] if
///   the repaired graph fails DAG validation.
///
/// # Complexity
/// - Time: `O(V + E + K log K)` where `K` is the number of removed edges.
/// - Auxiliary space: `O(V + E + K)` for traversal state, reconstructed edges,
///   and the returned [`CycleResolution`].
///
/// # Recursion Limit
/// Uses recursive DFS with call-stack depth bounded by `graph.node_count()`.
/// Very deep paths may overflow the thread stack.
pub fn resolve_cycles(graph: &Graph) -> Result<CycleResolution, AnalysisError> {
    let n = graph.node_count();
    let mut state = vec![VisitState::White; n];
    let mut retained_edges = Vec::with_capacity(graph.edge_count());
    let mut removed_edges = Vec::new();

    for root in 0..n {
        if state[root] == VisitState::White {
            dfs_classify(
                graph,
                root,
                &mut state,
                &mut retained_edges,
                &mut removed_edges,
            )?;
        }
    }

    removed_edges.sort_unstable();
    let repaired_graph = Graph::from_edges(n, retained_edges)?;
    let dag = Dag::try_new(repaired_graph)?;

    Ok(CycleResolution { dag, removed_edges })
}

fn dfs_classify(
    graph: &Graph,
    node: NodeId,
    state: &mut [VisitState],
    retained_edges: &mut Vec<Edge>,
    removed_edges: &mut Vec<Edge>,
) -> Result<(), AnalysisError> {
    state[node] = VisitState::Gray;
    let neighbors = graph
        .neighbors(node)
        .ok_or(AnalysisError::InternalInvariant {
            detail: "graph contract violated: missing neighbor slice",
        })?;

    for &next in neighbors {
        if next >= state.len() {
            return Err(AnalysisError::InternalInvariant {
                detail: "graph contract violated: neighbor id out of range",
            });
        }
        match state[next] {
            VisitState::Gray => {
                removed_edges.push(Edge::new(node, next));
            }
            VisitState::White => {
                retained_edges.push(Edge::new(node, next));
                dfs_classify(graph, next, state, retained_edges, removed_edges)?;
            }
            VisitState::Black => {
                retained_edges.push(Edge::new(node, next));
            }
        }
    }

    state[node] = VisitState::Black;
    Ok(())
}

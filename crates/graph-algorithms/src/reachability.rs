//! Iterative DFS reachability over directed graphs.

use graph_core::{Digraph, NodeId};

use crate::error::AnalysisError;

/// Computes all vertices reachable from `source` in `graph`, excluding
/// `source` itself, returned in strictly ascending [`NodeId`] order.
///
/// Uses an explicit stack and a boolean visited array, marking vertices on
/// push so each reachable vertex is pushed at most once. Cycles and self-loops
/// terminate without revisiting vertices, and `source` is always excluded from
/// the returned list even if a self-loop or directed cycle returns to it.
///
/// # Errors
/// - [`AnalysisError::InvalidSource`] if `source >= graph.node_count()`.
/// - [`AnalysisError::InternalInvariant`] if `graph` violates the [`Digraph`]
///   contract (missing neighbor slice or out-of-range neighbor ID).
///
/// # Complexity
/// - Time: `O(V + E_s)` where `V = graph.node_count()` and `E_s` is the number
///   of outgoing edges from vertices reachable from `source`.
/// - Auxiliary space: `O(V)` for the visited flags and explicit DFS stack.
pub fn reachable_from(graph: &impl Digraph, source: NodeId) -> Result<Vec<NodeId>, AnalysisError> {
    let n = graph.node_count();
    if source >= n {
        return Err(AnalysisError::InvalidSource {
            source,
            node_count: n,
        });
    }

    let mut visited = vec![false; n];
    let mut stack = Vec::new();
    visited[source] = true;
    stack.push(source);

    while let Some(u) = stack.pop() {
        let neighbors = graph.neighbors(u).ok_or(AnalysisError::InternalInvariant {
            detail: "digraph contract violated: missing neighbor slice",
        })?;
        for &v in neighbors {
            if v >= n {
                return Err(AnalysisError::InternalInvariant {
                    detail: "digraph contract violated: neighbor id out of range",
                });
            }
            if !visited[v] {
                visited[v] = true;
                stack.push(v);
            }
        }
    }

    let mut reachable = Vec::new();
    for (id, &is_visited) in visited.iter().enumerate() {
        if is_visited && id != source {
            reachable.push(id);
        }
    }
    Ok(reachable)
}

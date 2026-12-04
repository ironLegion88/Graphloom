//! Topological ordering for directed acyclic graphs.

use std::collections::VecDeque;

use graph_core::{Digraph, NodeId};

use crate::error::AnalysisError;

/// Computes a deterministic topological ordering of `graph` using Kahn's
/// algorithm.
///
/// Initially ready vertices (indegree `0`) are enqueued in ascending vertex ID
/// order (`0..graph.node_count()`), processed in FIFO order via a `VecDeque`,
/// and outgoing neighbors are visited in ascending order as provided by
/// [`Digraph::neighbors`].
///
/// # Errors
/// - [`AnalysisError::CyclicGraph`] if `graph` contains at least one directed
///   cycle (including self-loops).
/// - [`AnalysisError::InternalInvariant`] if `graph` violates the [`Digraph`]
///   contract (missing neighbor slice or out-of-range neighbor ID).
///
/// # Complexity
/// - Time: `O(V + E)`.
/// - Auxiliary space: `O(V)` for indegree counts and the ready queue.
pub fn topological_order(graph: &impl Digraph) -> Result<Vec<NodeId>, AnalysisError> {
    let n = graph.node_count();
    let mut indegree = vec![0usize; n];

    for u in 0..n {
        let neighbors = graph.neighbors(u).ok_or(AnalysisError::InternalInvariant {
            detail: "digraph contract violated: missing neighbor slice",
        })?;
        for &v in neighbors {
            if v >= n {
                return Err(AnalysisError::InternalInvariant {
                    detail: "digraph contract violated: neighbor id out of range",
                });
            }
            indegree[v] += 1;
        }
    }

    let mut queue = VecDeque::with_capacity(n);
    for (node, &deg) in indegree.iter().enumerate() {
        if deg == 0 {
            queue.push_back(node);
        }
    }

    let mut order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        let neighbors = graph.neighbors(u).ok_or(AnalysisError::InternalInvariant {
            detail: "digraph contract violated: missing neighbor slice",
        })?;
        for &v in neighbors {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                queue.push_back(v);
            }
        }
    }

    if order.len() != n {
        return Err(AnalysisError::CyclicGraph);
    }

    Ok(order)
}

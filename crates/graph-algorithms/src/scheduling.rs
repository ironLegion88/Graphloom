//! Dependency-safe parallel refresh scheduling on a validated [`Dag`].

use graph_core::NodeId;

use crate::dag::Dag;
use crate::error::AnalysisError;

/// A dependency-safe parallel refresh schedule starting from `source` on a
/// validated [`Dag`].
///
/// `source` itself is assumed already updated at step `0` and is excluded from
/// `batches`. Each round `batches[i]` contains all affected vertices whose
/// longest directed path from `source` in the DAG has length `i + 1`, sorted in
/// strictly ascending [`NodeId`] order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshSchedule {
    source: NodeId,
    batches: Vec<Vec<NodeId>>,
}

impl RefreshSchedule {
    /// Returns the initiating source vertex identifier.
    #[must_use]
    pub fn source(&self) -> NodeId {
        self.source
    }

    /// Returns the ordered sequence of parallel refresh batches.
    #[must_use]
    pub fn batches(&self) -> &[Vec<NodeId>] {
        &self.batches
    }
}

/// Computes the earliest dependency-safe parallel refresh schedule from
/// `source` on a validated [`Dag`].
///
/// Propagates longest-path distances from `source` (level `0`) along the
/// DAG's cached topological order. Only vertices reachable from `source` are
/// scheduled; unaffected predecessors of a reachable vertex are treated as
/// already satisfied and do not delay it. Vertices at level `k >= 1` are
/// placed into `batches[k - 1]` in strictly ascending [`NodeId`] order.
///
/// # Errors
/// - [`AnalysisError::InvalidSource`] if `source >= dag.graph().node_count()`.
/// - [`AnalysisError::InternalInvariant`] if the underlying graph violates the
///   [`Digraph`] contract.
///
/// # Complexity
/// - Time: `O(V + E_s)` where `V = dag.graph().node_count()` and `E_s` is the
///   number of outgoing edges from vertices reachable from `source`.
/// - Auxiliary space: `O(V)` for the level array.
pub fn refresh_schedule(dag: &Dag, source: NodeId) -> Result<RefreshSchedule, AnalysisError> {
    let graph = dag.graph();
    let n = graph.node_count();
    if source >= n {
        return Err(AnalysisError::InvalidSource {
            source,
            node_count: n,
        });
    }

    let mut level: Vec<Option<usize>> = vec![None; n];
    level[source] = Some(0);

    for &u in dag.topological_order() {
        let Some(u_level) = level[u] else {
            continue;
        };
        let next_level = u_level + 1;
        let neighbors = graph.neighbors(u).ok_or(AnalysisError::InternalInvariant {
            detail: "digraph contract violated: missing neighbor slice",
        })?;
        for &v in neighbors {
            if v >= n {
                return Err(AnalysisError::InternalInvariant {
                    detail: "digraph contract violated: neighbor id out of range",
                });
            }
            level[v] = Some(match level[v] {
                Some(existing) => existing.max(next_level),
                None => next_level,
            });
        }
    }

    let mut batches: Vec<Vec<NodeId>> = Vec::new();
    for (node, maybe_level) in level.iter().enumerate() {
        if let Some(lvl) = *maybe_level {
            if lvl == 0 {
                continue;
            }
            let batch_idx = lvl - 1;
            if batches.len() <= batch_idx {
                batches.resize_with(batch_idx + 1, Vec::new);
            }
            batches[batch_idx].push(node);
        }
    }

    Ok(RefreshSchedule { source, batches })
}

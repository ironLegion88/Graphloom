//! Validated immutable directed acyclic graph wrapper.

use graph_core::{Graph, NodeId};

use crate::error::AnalysisError;
use crate::topology::topological_order;

/// A validated, immutable directed acyclic graph (`Graph`) paired with a
/// precomputed topological ordering of all its vertices.
///
/// # Invariants
/// - `graph` is guaranteed to contain no directed cycles (including self-loops).
/// - `topological_order` contains every vertex in `0..graph.node_count()`
///   exactly once, and for every directed edge `u -> v` in `graph`, `u` appears
///   before `v` in `topological_order`.
/// - `Dag` never exposes `&mut Graph`, preserving acyclicity and the cached
///   topological order for the lifetime of the value.
#[derive(Debug, Clone)]
pub struct Dag {
    graph: Graph,
    topological_order: Vec<NodeId>,
}

impl Dag {
    /// Validates that `graph` is acyclic using [`topological_order`] and wraps
    /// it in an immutable [`Dag`].
    ///
    /// # Errors
    /// - [`AnalysisError::CyclicGraph`] if `graph` contains a directed cycle.
    /// - [`AnalysisError::InternalInvariant`] if `graph` violates the
    ///   [`graph_core::Digraph`] contract.
    pub fn try_new(graph: Graph) -> Result<Self, AnalysisError> {
        let topological_order = topological_order(&graph)?;
        Ok(Self {
            graph,
            topological_order,
        })
    }

    /// Returns a shared reference to the underlying validated [`Graph`].
    #[must_use]
    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    /// Returns the cached topological ordering of all vertices in the DAG.
    #[must_use]
    pub fn topological_order(&self) -> &[NodeId] {
        &self.topological_order
    }
}

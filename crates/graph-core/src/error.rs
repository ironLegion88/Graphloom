//! Error types for core directed graph construction and mutation.

use std::error::Error;
use std::fmt;

use crate::graph::{Edge, NodeId};

/// Errors returned by [`Graph`](crate::Graph) construction and edge operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// A node identifier is outside the valid range `0..node_count`.
    InvalidEndpoint {
        /// The out-of-range node identifier.
        node: NodeId,
        /// The graph's fixed vertex count.
        node_count: usize,
    },
    /// A duplicate directed edge was encountered during bulk construction.
    DuplicateEdge {
        /// The duplicated directed edge.
        edge: Edge,
    },
    /// The graph's edge count exceeded `usize::MAX`.
    EdgeCountOverflow,
    /// Memory allocation failed while sizing graph storage.
    AllocationFailed,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEndpoint { node, node_count } => write!(
                f,
                "invalid node endpoint {node} for graph with {node_count} nodes"
            ),
            Self::DuplicateEdge { edge } => {
                write!(f, "duplicate directed edge {} -> {}", edge.from, edge.to)
            }
            Self::EdgeCountOverflow => write!(f, "edge count overflowed usize"),
            Self::AllocationFailed => write!(f, "failed to allocate memory for graph storage"),
        }
    }
}

impl Error for GraphError {}

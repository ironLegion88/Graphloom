//! Error types for directed graph analysis, validation, and scheduling.

use std::error::Error;
use std::fmt;

use graph_core::{GraphError, NodeId};

/// Errors returned by graph analysis, DAG validation, repair, and scheduling
/// operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnalysisError {
    /// A source vertex identifier is outside `0..node_count`.
    InvalidSource {
        /// The out-of-range source vertex identifier.
        source: NodeId,
        /// The graph's fixed vertex count.
        node_count: usize,
    },
    /// A graph failed topological validation because it contains at least one
    /// directed cycle.
    CyclicGraph,
    /// An internal algorithm invariant failed.
    InternalInvariant {
        /// Static description of the violated invariant.
        detail: &'static str,
    },
    /// A core graph construction or lookup error occurred.
    Graph(GraphError),
}

impl fmt::Display for AnalysisError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSource { source, node_count } => write!(
                f,
                "invalid source node {source} for graph with {node_count} nodes"
            ),
            Self::CyclicGraph => write!(f, "graph contains a directed cycle"),
            Self::InternalInvariant { detail } => {
                write!(f, "internal analysis invariant violated: {detail}")
            }
            Self::Graph(err) => write!(f, "{err}"),
        }
    }
}

impl Error for AnalysisError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Graph(err) => Some(err),
            _ => None,
        }
    }
}

impl From<GraphError> for AnalysisError {
    fn from(err: GraphError) -> Self {
        Self::Graph(err)
    }
}

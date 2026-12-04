//! Core directed graph representation and read-only trait.

use crate::error::GraphError;

/// Contiguous zero-based vertex identifier (`0..node_count`).
pub type NodeId = usize;

/// A directed edge `from -> to` between two vertices.
///
/// `Edge` is a lightweight value type and does not borrow from [`Graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge {
    /// Source vertex identifier.
    pub from: NodeId,
    /// Target vertex identifier.
    pub to: NodeId,
}

impl Edge {
    /// Creates a directed edge `from -> to`.
    #[must_use]
    pub const fn new(from: NodeId, to: NodeId) -> Self {
        Self { from, to }
    }
}

/// Read-only interface for directed simple graphs (self-loops allowed) with
/// contiguous vertex identifiers `0..node_count`.
///
/// # Contract
/// Implementations must uphold the following invariants:
/// - Vertex identifiers are contiguous in `0..self.node_count()`.
/// - `self.neighbors(node)` returns `Some(slice)` if and only if `node < self.node_count()`.
/// - Each returned neighbor slice contains valid vertex IDs (`< self.node_count()`),
///   is sorted in strictly ascending order (no duplicates), and the sum of slice
///   lengths over all `0..self.node_count()` equals `self.edge_count()`.
/// - `node_count()`, `edge_count()`, and `neighbors()` remain stable across shared
///   borrows (`&self`).
pub trait Digraph {
    /// Returns the number of vertices in the graph.
    fn node_count(&self) -> usize;

    /// Returns the total number of directed edges in the graph.
    fn edge_count(&self) -> usize;

    /// Returns the sorted outgoing neighbor slice for `node`, or `None` if
    /// `node >= self.node_count()`.
    fn neighbors(&self, node: NodeId) -> Option<&[NodeId]>;
}

/// Directed simple graph (self-loops allowed, no parallel edges) stored as
/// sorted per-source adjacency lists.
///
/// # Invariants
/// - `adjacency.len()` is the fixed number of vertices (`0..node_count`).
/// - Every `to` in `adjacency[from]` satisfies `to < adjacency.len()`.
/// - Each `adjacency[from]` is sorted in strictly ascending order (no duplicates).
/// - `edge_count` equals the sum of `adjacency[from].len()` across all `from`.
#[derive(Debug, Clone)]
pub struct Graph {
    adjacency: Vec<Vec<NodeId>>,
    edge_count: usize,
}

impl Graph {
    /// Creates an empty directed graph with `node_count` isolated vertices and `0` edges.
    #[must_use]
    pub fn new(node_count: usize) -> Self {
        Self {
            adjacency: vec![Vec::new(); node_count],
            edge_count: 0,
        }
    }

    /// Fallibly creates an empty directed graph with `node_count` isolated vertices and `0` edges.
    ///
    /// # Errors
    /// Returns [`GraphError::AllocationFailed`] if the outer adjacency table cannot be allocated.
    pub fn try_new(node_count: usize) -> Result<Self, GraphError> {
        let mut adjacency = Vec::new();
        adjacency
            .try_reserve_exact(node_count)
            .map_err(|_| GraphError::AllocationFailed)?;
        adjacency.resize_with(node_count, Vec::new);
        Ok(Self {
            adjacency,
            edge_count: 0,
        })
    }

    /// Constructs a directed graph with `node_count` vertices from an iterator of edges.
    ///
    /// Appends edges per source vertex, validates all endpoints, skips sorting for
    /// already monotonic neighbor lists, sorts unsorted lists, rejects duplicate edges,
    /// and derives the cached `edge_count`.
    ///
    /// # Errors
    /// - [`GraphError::InvalidEndpoint`] if any edge has `from >= node_count` or `to >= node_count`.
    /// - [`GraphError::DuplicateEdge`] if the input contains duplicate directed edges.
    /// - [`GraphError::EdgeCountOverflow`] if the total number of edges overflows `usize`.
    /// - [`GraphError::AllocationFailed`] if memory allocation fails.
    pub fn from_edges(
        node_count: usize,
        edges: impl IntoIterator<Item = Edge>,
    ) -> Result<Self, GraphError> {
        let mut graph = Self::try_new(node_count)?;

        for edge in edges {
            graph.validate_node(edge.from)?;
            graph.validate_node(edge.to)?;
            let list = &mut graph.adjacency[edge.from];
            list.try_reserve(1)
                .map_err(|_| GraphError::AllocationFailed)?;
            list.push(edge.to);
        }

        let mut edge_count: usize = 0;
        for (from, neighbors) in graph.adjacency.iter_mut().enumerate() {
            if !is_non_decreasing(neighbors) {
                neighbors.sort_unstable();
            }
            if let Some(dup) = first_duplicate(neighbors) {
                return Err(GraphError::DuplicateEdge {
                    edge: Edge { from, to: dup },
                });
            }
            edge_count = edge_count
                .checked_add(neighbors.len())
                .ok_or(GraphError::EdgeCountOverflow)?;
        }

        graph.edge_count = edge_count;
        Ok(graph)
    }

    /// Returns the fixed number of vertices in the graph.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.adjacency.len()
    }

    /// Returns the total number of directed edges in the graph.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.edge_count
    }

    /// Returns the strictly ascending outgoing neighbor slice for `node`,
    /// or `None` if `node >= self.node_count()`.
    #[must_use]
    pub fn neighbors(&self, node: NodeId) -> Option<&[NodeId]> {
        self.adjacency.get(node).map(Vec::as_slice)
    }

    /// Checks whether the directed edge `from -> to` exists in the graph.
    ///
    /// # Errors
    /// Returns [`GraphError::InvalidEndpoint`] if `from >= self.node_count()`
    /// or `to >= self.node_count()`.
    pub fn has_edge(&self, from: NodeId, to: NodeId) -> Result<bool, GraphError> {
        self.validate_node(from)?;
        self.validate_node(to)?;
        Ok(self.adjacency[from].binary_search(&to).is_ok())
    }

    /// Inserts the directed edge `edge` if both endpoints are valid and it is not already present.
    ///
    /// Returns `Ok(true)` if the edge was inserted, or `Ok(false)` if the edge already existed
    /// (leaving the graph unchanged).
    ///
    /// # Errors
    /// - [`GraphError::InvalidEndpoint`] if `edge.from >= self.node_count()` or
    ///   `edge.to >= self.node_count()`. No mutation occurs on error.
    /// - [`GraphError::EdgeCountOverflow`] if inserting the edge would overflow `usize`.
    /// - [`GraphError::AllocationFailed`] if memory allocation fails.
    pub fn add_edge(&mut self, edge: Edge) -> Result<bool, GraphError> {
        self.validate_node(edge.from)?;
        self.validate_node(edge.to)?;

        match self.adjacency[edge.from].binary_search(&edge.to) {
            Ok(_) => Ok(false),
            Err(idx) => {
                let new_count = self
                    .edge_count
                    .checked_add(1)
                    .ok_or(GraphError::EdgeCountOverflow)?;
                let list = &mut self.adjacency[edge.from];
                list.try_reserve(1)
                    .map_err(|_| GraphError::AllocationFailed)?;
                list.insert(idx, edge.to);
                self.edge_count = new_count;
                Ok(true)
            }
        }
    }

    /// Removes the directed edge `edge` if both endpoints are valid and it is present.
    ///
    /// Returns `Ok(true)` if the edge was removed, or `Ok(false)` if the edge was absent
    /// (leaving the graph unchanged).
    ///
    /// # Errors
    /// Returns [`GraphError::InvalidEndpoint`] if `edge.from >= self.node_count()` or
    /// `edge.to >= self.node_count()`. No mutation occurs on error.
    pub fn remove_edge(&mut self, edge: Edge) -> Result<bool, GraphError> {
        self.validate_node(edge.from)?;
        self.validate_node(edge.to)?;

        match self.adjacency[edge.from].binary_search(&edge.to) {
            Ok(idx) => {
                self.adjacency[edge.from].remove(idx);
                self.edge_count -= 1;
                Ok(true)
            }
            Err(_) => Ok(false),
        }
    }

    fn validate_node(&self, node: NodeId) -> Result<(), GraphError> {
        let node_count = self.node_count();
        if node < node_count {
            Ok(())
        } else {
            Err(GraphError::InvalidEndpoint { node, node_count })
        }
    }
}

impl Digraph for Graph {
    fn node_count(&self) -> usize {
        self.node_count()
    }

    fn edge_count(&self) -> usize {
        self.edge_count()
    }

    fn neighbors(&self, node: NodeId) -> Option<&[NodeId]> {
        self.neighbors(node)
    }
}

fn is_non_decreasing(slice: &[NodeId]) -> bool {
    slice.windows(2).all(|w| w[0] <= w[1])
}

fn first_duplicate(sorted_or_monotonic: &[NodeId]) -> Option<NodeId> {
    sorted_or_monotonic
        .windows(2)
        .find(|w| w[0] == w[1])
        .map(|w| w[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monotonic_and_duplicate_helpers() {
        assert!(is_non_decreasing(&[]));
        assert!(is_non_decreasing(&[3]));
        assert!(is_non_decreasing(&[1, 2, 2, 5]));
        assert!(!is_non_decreasing(&[1, 3, 2]));

        assert_eq!(first_duplicate(&[]), None);
        assert_eq!(first_duplicate(&[1, 2, 3]), None);
        assert_eq!(first_duplicate(&[1, 2, 2, 3]), Some(2));
        assert_eq!(first_duplicate(&[0, 0, 1, 1]), Some(0));
    }

    #[test]
    fn try_new_rejects_excessive_allocation() {
        assert_eq!(
            Graph::try_new(usize::MAX).unwrap_err(),
            GraphError::AllocationFailed
        );
    }
}

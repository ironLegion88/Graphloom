//! Deterministic structured, targeted, and seeded random graph generators.
//!
//! This module is compiled only for examples and tests (using `rand` and
//! `rand_chacha` from `[dev-dependencies]`), keeping the production `graph-cli`
//! evaluator binary free of RNG dependencies.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

use graph_core::{Edge, Graph, GraphError, NodeId};
use rand::RngExt;
use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha20Rng;

/// Policy controlling whether self-loops (`u -> u`) are permitted in generated graphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfLoopPolicy {
    /// Self-loops `u -> u` may be generated.
    Allow,
    /// Self-loops `u -> u` are forbidden.
    Forbid,
}

/// Errors produced during graph generation.
#[derive(Debug, PartialEq, Eq)]
pub enum GenerationError {
    /// Requested edge count exceeds the maximum possible simple-graph edges for the configuration.
    TooManyEdges {
        node_count: usize,
        requested_edges: usize,
        max_edges: usize,
    },
    /// Generator parameters are invalid or overflow `usize`.
    InvalidParameter { message: String },
    /// Underlying `Graph` construction failed.
    GraphBuild { source: GraphError },
}

impl fmt::Display for GenerationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyEdges {
                node_count,
                requested_edges,
                max_edges,
            } => write!(
                f,
                "cannot generate {requested_edges} edges for {node_count} nodes (maximum feasible is {max_edges})"
            ),
            Self::InvalidParameter { message } => {
                write!(f, "invalid generator parameter: {message}")
            }
            Self::GraphBuild { source } => {
                write!(f, "failed to construct generated graph: {source}")
            }
        }
    }
}

impl Error for GenerationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::GraphBuild { source } => Some(source),
            _ => None,
        }
    }
}

impl From<GraphError> for GenerationError {
    fn from(source: GraphError) -> Self {
        Self::GraphBuild { source }
    }
}

/// Returns the maximum number of distinct directed edges for `node_count` vertices
/// under the given [`SelfLoopPolicy`].
pub fn max_directed_edges(
    node_count: usize,
    self_loops: SelfLoopPolicy,
) -> Result<usize, GenerationError> {
    match self_loops {
        SelfLoopPolicy::Allow => {
            node_count
                .checked_mul(node_count)
                .ok_or_else(|| GenerationError::InvalidParameter {
                    message: format!(
                        "node_count {node_count} overflows maximum directed edge count"
                    ),
                })
        }
        SelfLoopPolicy::Forbid => {
            if node_count <= 1 {
                Ok(0)
            } else {
                node_count.checked_mul(node_count - 1).ok_or_else(|| {
                    GenerationError::InvalidParameter {
                        message: format!(
                            "node_count {node_count} overflows maximum directed edge count"
                        ),
                    }
                })
            }
        }
    }
}

/// Returns the maximum number of distinct edges for a DAG on `node_count` vertices.
pub fn max_dag_edges(node_count: usize) -> Result<usize, GenerationError> {
    if node_count <= 1 {
        Ok(0)
    } else {
        let product = node_count.checked_mul(node_count - 1).ok_or_else(|| {
            GenerationError::InvalidParameter {
                message: format!("node_count {node_count} overflows maximum DAG edge count"),
            }
        })?;
        Ok(product / 2)
    }
}

/// Samples `count` distinct integers uniformly from `0..total` in O(count) time
/// using Floyd's algorithm, avoiding unbounded rejection near saturation.
fn sample_distinct_indices(total: usize, count: usize, rng: &mut ChaCha20Rng) -> Vec<usize> {
    let mut selected = HashSet::with_capacity(count);
    let start = total - count;
    for i in start..total {
        let candidate = rng.random_range(0..=i);
        if !selected.insert(candidate) {
            selected.insert(i);
        }
    }
    let mut result: Vec<usize> = selected.into_iter().collect();
    result.sort_unstable();
    result
}

/// Generates a seeded random directed simple graph `G(n, m)` with exact vertex and edge counts.
///
/// Uses `ChaCha20Rng::seed_from_u64(seed)` and Floyd's sampling without replacement,
/// ensuring finite O(m) generation even at full edge saturation.
pub fn random_directed_graph(
    node_count: usize,
    edge_count: usize,
    self_loops: SelfLoopPolicy,
    seed: u64,
) -> Result<Graph, GenerationError> {
    let max_edges = max_directed_edges(node_count, self_loops)?;
    if edge_count > max_edges {
        return Err(GenerationError::TooManyEdges {
            node_count,
            requested_edges: edge_count,
            max_edges,
        });
    }
    if edge_count == 0 {
        return Ok(Graph::try_new(node_count)?);
    }

    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let indices = sample_distinct_indices(max_edges, edge_count, &mut rng);

    let edges = indices.into_iter().map(|idx| match self_loops {
        SelfLoopPolicy::Allow => {
            let from = idx / node_count;
            let to = idx % node_count;
            Edge::new(from, to)
        }
        SelfLoopPolicy::Forbid => {
            let stride = node_count - 1;
            let from = idx / stride;
            let raw_to = idx % stride;
            let to = if raw_to >= from { raw_to + 1 } else { raw_to };
            Edge::new(from, to)
        }
    });

    Ok(Graph::from_edges(node_count, edges)?)
}

/// Generates a seeded random DAG with exact vertex and edge counts.
///
/// Shuffles `0..node_count` with Fisher-Yates using `ChaCha20Rng::seed_from_u64(seed)`,
/// then samples `edge_count` distinct forward pairs `(i, j)` with `0 <= i < j < node_count`
/// via Floyd's algorithm and emits `perm[i] -> perm[j]`.
pub fn random_dag(
    node_count: usize,
    edge_count: usize,
    seed: u64,
) -> Result<Graph, GenerationError> {
    let max_edges = max_dag_edges(node_count)?;
    if edge_count > max_edges {
        return Err(GenerationError::TooManyEdges {
            node_count,
            requested_edges: edge_count,
            max_edges,
        });
    }
    if edge_count == 0 {
        return Ok(Graph::try_new(node_count)?);
    }

    let mut rng = ChaCha20Rng::seed_from_u64(seed);
    let mut perm: Vec<NodeId> = (0..node_count).collect();
    perm.shuffle(&mut rng);

    let indices = sample_distinct_indices(max_edges, edge_count, &mut rng);
    let edges = indices.into_iter().map(|idx| {
        // Triangular index mapping: k = b*(b-1)/2 + a with 0 <= a < b < node_count.
        let k = idx as u128;
        let b = (1 + 8 * k).isqrt().div_ceil(2) as usize;
        let tri = b * (b - 1) / 2;
        let a = idx - tri;
        Edge::new(perm[a], perm[b])
    });

    Ok(Graph::from_edges(node_count, edges)?)
}

/// Builds a deterministic mixed structured graph (`N = 56`, `M = 60`) combining:
/// - Component 1 (`0..16`): layered DAG with diamonds and a shortcut edge (`0 -> 6`)
/// - Component 2 (`16..28`): overlapping cycles (`16..22`, `19->22->23->19`) with outgoing tail (`23..28`)
/// - Component 3 (`28..36`): self-loop (`28 -> 28`), 3-cycle, 2-cycle, and tail
/// - Component 4 (`36..52`): disconnected directed chain
/// - Isolates (`52..56`): 4 isolated vertices
pub fn structured_mixed_graph() -> Result<Graph, GenerationError> {
    let node_count = 56;
    let edges = [
        // Component 1: layered DAG with diamonds and shortcut (0..16)
        (0, 1),
        (0, 2),
        (0, 6), // shortcut
        (1, 3),
        (1, 4),
        (2, 4),
        (2, 5),
        (3, 6),
        (4, 6),
        (4, 7),
        (5, 7),
        (6, 8),
        (6, 9),
        (7, 9),
        (7, 10),
        (8, 11),
        (9, 12),
        (9, 13),
        (10, 14),
        (14, 15),
        // Component 2: overlapping cycles + outgoing tail (16..28)
        (16, 17),
        (17, 18),
        (18, 19),
        (19, 20),
        (20, 21),
        (21, 16),
        (18, 16), // chord cycle
        (20, 17), // overlapping chord cycle
        (19, 22),
        (22, 23),
        (23, 19), // attached cycle
        (23, 24),
        (24, 25),
        (25, 26),
        (26, 27),
        // Component 3: self-loop + 3-cycle + 2-cycle + tail (28..36)
        (28, 28), // self-loop
        (28, 29),
        (29, 30),
        (30, 31),
        (31, 29),
        (30, 32),
        (32, 33),
        (33, 32), // reverse pair / 2-cycle
        (33, 34),
        (34, 35),
        // Component 4: disconnected chain (36..52)
        (36, 37),
        (37, 38),
        (38, 39),
        (39, 40),
        (40, 41),
        (41, 42),
        (42, 43),
        (43, 44),
        (44, 45),
        (45, 46),
        (46, 47),
        (47, 48),
        (48, 49),
        (49, 50),
        (50, 51),
    ];

    Ok(Graph::from_edges(
        node_count,
        edges.into_iter().map(|(u, v)| Edge::new(u, v)),
    )?)
}

/// Builds a directed chain DAG `0 -> 1 -> ... -> node_count - 1`.
#[allow(dead_code)]
pub fn chain_dag(node_count: usize) -> Result<Graph, GenerationError> {
    if node_count <= 1 {
        return Ok(Graph::try_new(node_count)?);
    }
    let edges = (0..node_count - 1).map(|u| Edge::new(u, u + 1));
    Ok(Graph::from_edges(node_count, edges)?)
}

/// Builds a star fan-out DAG `0 -> 1, 0 -> 2, ..., 0 -> node_count - 1`.
#[allow(dead_code)]
pub fn star_dag(node_count: usize) -> Result<Graph, GenerationError> {
    if node_count <= 1 {
        return Ok(Graph::try_new(node_count)?);
    }
    let edges = (1..node_count).map(|v| Edge::new(0, v));
    Ok(Graph::from_edges(node_count, edges)?)
}

/// Builds a complete-bipartite-layered DAG connecting each layer `k` to all nodes in layer `k + 1`.
#[allow(dead_code)]
pub fn layered_dag(layer_sizes: &[usize]) -> Result<Graph, GenerationError> {
    let mut offsets = Vec::with_capacity(layer_sizes.len());
    let mut total_nodes: usize = 0;
    for &size in layer_sizes {
        offsets.push(total_nodes);
        total_nodes =
            total_nodes
                .checked_add(size)
                .ok_or_else(|| GenerationError::InvalidParameter {
                    message: "layer sizes overflow node count".to_owned(),
                })?;
    }

    let mut edges = Vec::new();
    for w in 0..layer_sizes.len().saturating_sub(1) {
        let u_start = offsets[w];
        let u_end = u_start + layer_sizes[w];
        let v_start = offsets[w + 1];
        let v_end = v_start + layer_sizes[w + 1];
        for u in u_start..u_end {
            for v in v_start..v_end {
                edges.push(Edge::new(u, v));
            }
        }
    }

    Ok(Graph::from_edges(total_nodes, edges)?)
}

/// Builds disjoint directed rings of the specified sizes (a ring of size 1 is a self-loop).
#[allow(dead_code)]
pub fn disjoint_rings(ring_sizes: &[usize]) -> Result<Graph, GenerationError> {
    let mut total_nodes: usize = 0;
    for &size in ring_sizes {
        if size == 0 {
            return Err(GenerationError::InvalidParameter {
                message: "ring size must be at least 1".to_owned(),
            });
        }
        total_nodes =
            total_nodes
                .checked_add(size)
                .ok_or_else(|| GenerationError::InvalidParameter {
                    message: "ring sizes overflow node count".to_owned(),
                })?;
    }

    let mut edges = Vec::with_capacity(total_nodes);
    let mut base = 0;
    for &size in ring_sizes {
        for offset in 0..size {
            let from = base + offset;
            let to = base + ((offset + 1) % size);
            edges.push(Edge::new(from, to));
        }
        base += size;
    }

    Ok(Graph::from_edges(total_nodes, edges)?)
}

/// Builds a targeted fixture (`N = 10`, `M = 13`) with overlapping cycles, a self-loop,
/// a reverse pair, an outgoing acyclic tail, and an isolated node.
pub fn targeted_overlapping_cycles() -> Result<Graph, GenerationError> {
    let edges = [
        (0, 1),
        (1, 2),
        (2, 0), // 3-cycle
        (1, 3),
        (3, 0), // overlapping 3-cycle sharing 0->1
        (2, 2), // self-loop on cyclic node
        (4, 5),
        (5, 4), // 2-cycle / reverse pair
        (3, 6),
        (6, 7),
        (7, 8), // outgoing tail
        (5, 8), // bridge from 2-cycle to tail
        (8, 8), // self-loop on sink
                // node 9 is isolated
    ];
    Ok(Graph::from_edges(
        10,
        edges.into_iter().map(|(u, v)| Edge::new(u, v)),
    )?)
}

/// Writes `graph` in canonical Graphloom input format (`N M` header followed by sorted `u v` lines).
pub fn write_graph_text(writer: &mut impl Write, graph: &Graph) -> io::Result<()> {
    writeln!(writer, "{} {}", graph.node_count(), graph.edge_count())?;
    for u in 0..graph.node_count() {
        if let Some(neighbors) = graph.neighbors(u) {
            for &v in neighbors {
                writeln!(writer, "{u} {v}")?;
            }
        }
    }
    Ok(())
}

/// Saves `graph` to `path` using buffered I/O and flushes before returning.
#[allow(dead_code)]
pub fn save_graph_file(path: impl AsRef<Path>, graph: &Graph) -> io::Result<()> {
    let file = File::create(path)?;
    let mut writer = BufWriter::new(file);
    write_graph_text(&mut writer, graph)?;
    writer.flush()
}

//! Cycle existence detection and complete canonical simple-cycle enumeration.

use graph_core::{Digraph, NodeId};

use crate::scc::strongly_connected_components;

/// A canonical simple directed cycle in a graph.
///
/// Vertices are stored once in traversal order starting from the cycle's
/// minimum vertex identifier, without repeating the closing start vertex.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cycle {
    nodes: Vec<NodeId>,
}

impl Cycle {
    /// Returns the ordered slice of distinct vertices forming this cycle,
    /// starting at its minimum vertex identifier.
    ///
    /// A self-loop `u -> u` is represented as `&[u]`.
    #[must_use]
    pub fn nodes(&self) -> &[NodeId] {
        &self.nodes
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    White,
    Gray,
    Black,
}

/// Returns `true` if `graph` contains at least one directed cycle (including
/// self-loops), using three-color depth-first search.
///
/// # Complexity
/// - Time: `O(V + E)`.
/// - Auxiliary space: `O(V)` for vertex color state.
///
/// # Recursion Limit
/// Uses recursive DFS with call-stack depth bounded by `graph.node_count()`.
/// Very deep paths may overflow the thread stack.
#[must_use]
pub fn has_cycle(graph: &impl Digraph) -> bool {
    let n = graph.node_count();
    let mut color = vec![Color::White; n];

    for root in 0..n {
        if color[root] == Color::White && dfs_has_cycle(graph, root, &mut color) {
            return true;
        }
    }
    false
}

fn dfs_has_cycle<G: Digraph>(graph: &G, node: NodeId, color: &mut [Color]) -> bool {
    color[node] = Color::Gray;
    let neighbors = graph.neighbors(node).unwrap_or(&[]);
    for &next in neighbors {
        if next >= color.len() {
            continue;
        }
        match color[next] {
            Color::Gray => return true,
            Color::White => {
                if dfs_has_cycle(graph, next, color) {
                    return true;
                }
            }
            Color::Black => {}
        }
    }
    color[node] = Color::Black;
    false
}

/// Enumerates all distinct simple directed cycles in `graph` using
/// SCC-restricted canonical DFS.
///
/// Each cycle is represented canonically with its minimum vertex identifier
/// first and without repeating the closing start vertex. The returned vector
/// contains no rotated duplicates, includes self-loops (including self-loops
/// within larger SCCs), preserves distinct reverse cycles when present, and is
/// sorted lexicographically by vertex sequence.
///
/// # Completeness and Output Limits
/// This function imposes no artificial cap on the number of enumerated cycles.
/// In sparse graphs with modest cyclic components it completes quickly, but
/// dense cyclic components can contain exponentially or factorially many
/// simple cycles; both runtime and output size can grow accordingly.
///
/// # Recursion Limit
/// Both the initial Kosaraju SCC decomposition and the canonical path search
/// are recursive with call-stack depth bounded by `graph.node_count()`. Very
/// deep paths may overflow the thread stack.
#[must_use]
pub fn enumerate_cycles(graph: &impl Digraph) -> Vec<Cycle> {
    let n = graph.node_count();
    if n == 0 {
        return Vec::new();
    }

    let sccs = strongly_connected_components(graph);
    let mut component_of = vec![0usize; n];
    for (comp_id, comp) in sccs.iter().enumerate() {
        for &node in comp {
            component_of[node] = comp_id;
        }
    }

    let mut in_path = vec![false; n];
    let mut path = Vec::new();
    let mut cycles = Vec::new();

    for (comp_id, comp) in sccs.iter().enumerate() {
        if comp.len() == 1 {
            let u = comp[0];
            let neighbors = graph.neighbors(u).unwrap_or(&[]);
            if neighbors.binary_search(&u).is_ok() {
                cycles.push(Cycle { nodes: vec![u] });
            }
            continue;
        }

        for &start in comp {
            path.clear();
            path.push(start);
            in_path[start] = true;
            search_cycles(
                graph,
                start,
                start,
                comp_id,
                &component_of,
                &mut in_path,
                &mut path,
                &mut cycles,
            );
            in_path[start] = false;
            path.pop();
        }
    }

    cycles.sort_unstable();
    cycles
}

#[allow(clippy::too_many_arguments)]
fn search_cycles<G: Digraph>(
    graph: &G,
    node: NodeId,
    start: NodeId,
    comp_id: usize,
    component_of: &[usize],
    in_path: &mut [bool],
    path: &mut Vec<NodeId>,
    cycles: &mut Vec<Cycle>,
) {
    let neighbors = graph.neighbors(node).unwrap_or(&[]);
    for &next in neighbors {
        if next >= component_of.len() || component_of[next] != comp_id || next < start {
            continue;
        }
        if next == start {
            cycles.push(Cycle {
                nodes: path.clone(),
            });
            continue;
        }
        if in_path[next] {
            continue;
        }
        in_path[next] = true;
        path.push(next);
        search_cycles(
            graph,
            next,
            start,
            comp_id,
            component_of,
            in_path,
            path,
            cycles,
        );
        path.pop();
        in_path[next] = false;
    }
}

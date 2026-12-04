//! Strongly connected components via Kosaraju's two-pass algorithm.

use graph_core::{Digraph, NodeId};

/// Computes all strongly connected components (SCCs) of `graph` using
/// Kosaraju's two-pass algorithm.
///
/// Each returned component has its member vertex identifiers sorted in
/// ascending order, and the outer list of components is sorted in ascending
/// order by each component's minimum member identifier. All vertices in
/// `0..graph.node_count()` are partitioned across the returned components,
/// including isolated vertices.
///
/// # Complexity
/// - Time: `O(V + E + V log V)` (`O(V + E)` for both DFS passes and transpose
///   construction, plus component normalization).
/// - Auxiliary space: `O(V + E)` for the temporary transpose adjacency lists
///   and traversal state.
///
/// # Recursion Limit
/// Both DFS passes are recursive with call-stack depth bounded by
/// `graph.node_count()`. Very deep paths (e.g., long chains of tens of
/// thousands of vertices) may overflow the thread stack.
#[must_use]
pub fn strongly_connected_components(graph: &impl Digraph) -> Vec<Vec<NodeId>> {
    let n = graph.node_count();
    if n == 0 {
        return Vec::new();
    }

    let mut visited = vec![false; n];
    let mut finish_order = Vec::with_capacity(n);
    for root in 0..n {
        if !visited[root] {
            dfs_finish_order(graph, root, &mut visited, &mut finish_order);
        }
    }

    let mut transpose = vec![Vec::new(); n];
    for (u, _) in (0..n).enumerate() {
        let neighbors = graph.neighbors(u).unwrap_or(&[]);
        for &v in neighbors {
            if v < n {
                transpose[v].push(u);
            }
        }
    }

    visited.fill(false);
    let mut sccs = Vec::new();
    for &start in finish_order.iter().rev() {
        if !visited[start] {
            let mut component = Vec::new();
            dfs_collect_component(&transpose, start, &mut visited, &mut component);
            component.sort_unstable();
            sccs.push(component);
        }
    }

    sccs.sort_unstable_by_key(|component| component[0]);
    sccs
}

fn dfs_finish_order<G: Digraph>(
    graph: &G,
    node: NodeId,
    visited: &mut [bool],
    finish_order: &mut Vec<NodeId>,
) {
    visited[node] = true;
    let neighbors = graph.neighbors(node).unwrap_or(&[]);
    for &next in neighbors {
        if next < visited.len() && !visited[next] {
            dfs_finish_order(graph, next, visited, finish_order);
        }
    }
    finish_order.push(node);
}

fn dfs_collect_component(
    transpose: &[Vec<NodeId>],
    node: NodeId,
    visited: &mut [bool],
    component: &mut Vec<NodeId>,
) {
    visited[node] = true;
    component.push(node);
    for &next in &transpose[node] {
        if !visited[next] {
            dfs_collect_component(transpose, next, visited, component);
        }
    }
}

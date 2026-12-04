# Algorithm contracts and correctness (assignment v1)

Notation: V nodes, E unique directed edges, C distinct simple cycles, L=sum cycle lengths, Q=number of examined path-prefix/edge steps in canonical search, K removed edges, E_s edges with reachable tails, r affected nodes, b batches. Exclude returned output from auxiliary bounds unless stated. Complexity claims below include indexed-array initialization and sorting when relevant.

## A1 Cycle existence and DFS classification (D14, D17)
Initialize color[0..V]=white. For roots 0..V: if white, enter DFS (mark gray); for each outgoing neighbor ascending: white→visit recursively, gray→record back edge or return true for existence-only routine, black→ignore; exit mark black. For full classification do not stop at first back edge. A self-loop is gray→gray. Gray vertices are active ancestors; back edge closes a path. Conversely in any directed cycle, first-discovered vertex remains an ancestor while other cycle vertices are explored; a back edge exists. Time O(V+E), auxiliary O(V); full back-edge record O(K). Do not claim DFS witness enumeration is complete. Recursive depth <=V and may overflow for adversarial/deep input; not a memory safety violation but runtime limitation. Use separate existence utility or shared DFS classifier where clear, not redundant whole-graph passes merely for reporting.

## A2 Kosaraju SCCs (D15)
1. DFS original across all roots, push node to finish order **on exit**.
2. Build transpose via incoming lists (each original u→v yields v→u); keep all nodes, including isolates.
3. Reset visited. Iterate decreasing finish order, DFS transpose and collect component members. Return all SCCs; cyclic iff size>1 or singleton has self-loop. Deterministic normalized output. SCC theorem: condensation is acyclic; descending finishing order isolates one SCC at a time in transpose. Time O(V+E) traversal + normalization if sorted via comparison; can construct component ordering in O(V) by scanning node IDs after assignment. Aux O(V+E) for transpose plus O(V) state. Test both self-loop singletons and noncyclic downstream nodes.

## A3 Complete SCC-restricted canonical DFS (D16-C, D18)
Compute component membership. For each cyclic component, each start s in ascending ID:
```
path=[s]; in_path[s]=true
search(u):
  for v in neighbors(u):
    if component[v] != component[s] or v < s: continue
    if v == s: emit copy(path); continue
    if in_path[v]: continue
    in_path[v]=true; path.push(v)
    search(v)
    path.pop(); in_path[v]=false
search(s); in_path[s]=false
```
Allocate membership/path flags once per enumeration; no global visited pruning within backtracking. Includes self-loops within larger SCCs. Emit nodes once, no repeated closing node internally. Every emitted path closes via existing edge and has unique vertices. Each simple cycle stays inside one SCC and has a unique smallest node; search from it follows the entire cycle, so complete. No rotated duplicates; reverse distinct when present. Sort final cycle vector lexicographically; worst comparison sorting O(VC log C) (may avoid via traversal order with careful proof). O(V+E+Q+L) search + normalization, aux O(V+E) SCC state + O(L) results. Q can be exponential/factorial; Johnson is deferred, not claimed implemented. No output cap. Warn about large arbitrary graphs in documentation. For report cite verified algorithm sources if used (Johnson 1975 DOI 10.1137/0204007 for theoretical alternative).

## A4 Deterministic global DFS repair (D19-B/D20-A/D21-D/D22-C)
Run A1 over immutable original, ascending roots/neighbors; for each examined edge classify against current color. Record every gray edge, otherwise retain edge, recursing on white after classifying that edge. Do not re-run DFS on progressively mutated graph. Retained per-source order stays ascending. Build new graph with same V using retained edges; edge count derived. Efficient approach: per-source retained lists or flat edge staging in traversal order (each source's subsequence sorted); `Graph::from_edges` skips sort for sorted lists. Validate repaired graph via A5. Sort removal record; report exact differences. No edge outside original is introduced. All directed cycles have a DFS back edge, so deletion of all back edges yields DAG. Alternative proof: each retained edge points from greater to lower DFS finishing time. Not minimum feedback arc set. O(V+E) traversal + reconstruction if sorted paths; O(K log K) output sorting if needed (can instead collect by ascending source/neighbor after markings). Aux O(V+E+K) including repaired graph/retained edges; original separate. If graph acyclic, empty removal record, same edges. Never assume a particular shared edge is the chosen one.

**Consequence:** any nontrivial SCC has mutual reachability which no DAG on same vertices can preserve fully. Report original vs repaired reachable pair totals, number of changed source sets (repair is subgraph, so different cardinality implies different set). Count only other reachable vertices. Explicitly label schedules as valid for repaired graph, not all original dependencies. Example from graph1: ascending traversal reaches cycle from 2→4→10 before 10 is a root; actual removal set in oracle JSON, not guessed 18→10. Do not optimize removal set against fixtures. Alternative strict reject, partial, condensation and source-specific repair are theoretical in this release.

## A5 Topological order and DAG wrapper (D36)
Compute indegrees of every node, including isolates. Enqueue ascending all zero-indegree nodes; FIFO, pop once, decrement each outgoing neighbor; push at zero. A full order exists iff DAG. If processed count != V return cyclic error (remaining nodes may be downstream, not necessarily cyclic). Each edge's tail precedes head. O(V+E), aux O(V). Cache order in immutable Dag owning graph, invalidate by never exposing mutable graph. Empty graph valid. No extra topo validation per source.

## A6 Standalone reachability (D24-A)
Check source valid. Mark source visited immediately, push source; pop stack, mark unseen neighbors **on push** to avoid duplicate work, continue until empty. Return ascending IDs with visited=true except source. Cycles and self-loops terminate. Every visited node reachable by induction; all reachable visited by path induction. O(V+E_s) including flags + sorted scan, O(V) auxiliary + O(r) output. Traversal alone O(V_s+E_s). No BFS-distance schedule.

## A7 Earliest dependency-safe batches (D25-D/D26-B/D27-B)
Given validated Dag and valid source s, set level[s]=Some(0), others None. Iterate cached whole topo order. For each u with Some(l), for each successor v set level[v]=Some(max(existing if any, l+1)). Skip None tails. Scan level array ascending IDs: ignore None and s; append v to batches[level[v]-1], extending as needed. No empty internal rounds on reachable DAG: a longest path to a node at level k includes nodes attaining all lower levels (else longest path could be extended). Output owns batches, source. All edges between reachable nodes satisfy level[v]>=level[u]+1; unaffected predecessors are presumed satisfied. By topological induction levels equal longest path distances; every path gives a lower bound, so levels are earliest possible under unit-step unlimited-parallelism semantics. Every other reachable vertex scheduled once, no unaffected vertex or source. `s->a`, `s->b`, `a->b` produces [a], [b], not [a,b]. Unchanged `u->b` doesn't block b. Sinks/isolates empty schedule. O(V+E_s) time, O(V) workspace + O(r+b) output. One cached topo O(V+E). All-source O(V^2+sum E_s) <=O(V(V+E)), plus formatting and separate original reachability diagnostics of same worst-case order. Stream each schedule, don't retain O(V^2) output in memory. D25-C batched Kahn on affected induced subgraph (source as completed) is the independent test-only reference; same earliest levels. No actual parallel execution.

## A8 CLI sequence
Parse; enumerate original cycles (may derive cycle existence from result); repair once; report removed edges and validate; compute aggregate reachability comparisons; iterate all sources and stream schedules; flush. Errors stderr, nonzero. A1 standalone function remains tested. Graph IDs ascending; no fixture-specific logic. Raw official output captured from actual Rust executable only. Example assignment five-node graph 5 4 / 0 1 / 1 2 / 2 0 / 3 3: cycles [0,1,2],[3]; remove 2→0,3→3; schedules source 0 [[1],[2]], 1 [[2]], 2/3/4 empty. Original reachable pairs 6, repaired 3, changed sources 2 (1 and 2). Source 0 unaffected by deletion in its reachable set.

## Complexity cautions
Sorted vector insertion/deletion O(d+) shift, edge existence O(log d+). Bulk O(V+E + sum d log d) plus input bytes. Vector header/storage estimates are not measured heap use. Full cycle output may be factorial, all-source schedule output can be quadratic; streaming schedules limits working memory but not total output. Recursion stack limitations must be reported; no performance claims for 100k-node dense cyclic graphs. Test-specific oracle algorithms not shipped in runtime.

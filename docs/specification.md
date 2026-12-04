# Assignment requirements and behavior (v1)

Source documents: `references/Graphs and dependencies.pdf` (original, one page); `references/CS-2102 Assignment 6 – Evaluation on Provided Graphs.pdf` (additional evaluation, pp.1–2). The second is additive. Deadline 6 December 2026, 11:59 PM (course local time assumed). Report is major grading basis and should ideally not be AI generated. No spreadsheet engine is requested.

## Requirement traceability (status lives in master plan)
| ID | Requirement | Source | Decision / implementation task | Verification |
|---|---|---|---|---|
| R01 | Directed graph in Rust | original | D02–D13 / T01 | graph API tests |
| R02 | Directional edges; no symmetry assumption | both | D02/D23 / T01 | reverse pair and reachability |
| R03 | Self-loops legal | both | D35 / T01/T03 | loops and parser |
| R04 | Disconnected and isolated nodes | both | D02 / T01/T02 | isolates + disconnected fixtures |
| R05 | Detect and display cycles | both | D14–D18 / T03 | exact cycle sets, acyclic message |
| R06 | Reachability analysis | original | D24 / T05 | DFS vs BFS/oracle |
| R07 | Schedule for every node | both | D27–D29 / T05/T07 | every source exactly once |
| R08 | Parallel groups per step | both | D25–D28 / T05 | longest path vs Kahn layers |
| R09 | Appropriate data structures and graph traits | original | D02–D08/D31–D35 / T01 | API and invariants |
| R10 | Modular efficient implementation | original | D01/D14–D29 / all | workspace, proofs, timings |
| R11 | Generated determined structure >=50 nodes, >=40 edges | original | D43 / T06 | generated files and counts |
| R12 | Generated random graph >=50 nodes, >=40 edges | original | D44–D45 / T06 | seed and exact counts |
| R13 | Evaluate both supplied graphs | evaluation p1 | T07/T08 | output and independent comparison |
| R14 | CLI path argument, exact Cargo commands | evaluation p1 | D01/D41 / T00/T07 | root invocation tests |
| R15 | Preserve header N, including isolates | evaluation p1 | D38 / T02 | parser tests |
| R16 | State cyclic graph scheduling behavior | evaluation p1 | D19–D22 / T04 | reported removals/valid DAG |
| R17 | Full, exact output; no trimming; named files | evaluation pp1–2 | D42/D50 / T09 | capture + byte comparison |
| R18 | Exact build/run instructions | evaluation p1 | T00/T09 | clean checkout run |
| R19 | Report covering major choices | evaluation p2 | T10 | human review + claim audit |
| R20 | Cargo project + report + output ZIP | evaluation p2 | T11 | unpack/build/archive inventory |

Complete simple-cycle enumeration is a chosen stronger target: original says cycle existence or better all simple cycles; evaluation says list every cycle found. Not a claim that all simple cycles is unambiguously mandatory. Use the stronger target for both supplied inputs and general feasible graphs.

## Approved interpretation
- Directed simple graph G=(V,E) with V={0,...,N-1}, unique directed edges, loops valid. u→v means v depends on u. Each source has already changed at time zero; exclude source from refresh batches even if self-reachable in original graph.
- Enumerate all distinct simple cycles of original graph. Rotations equivalent, reversal distinct if edges exist; singleton loop included. Print closed path. If none, explicitly say acyclic.
- Deterministic global repair: DFS over ascending roots and ascending neighbors on original graph; classify edge to gray as back edge; record and remove exactly those edges from a separate graph, not from the traversal graph. Validate DAG. This is policy, not minimum feedback arc set and not semantics-preserving. No special-case graph IDs or cycle patterns.
- Reachability function works on original or DAG; returns other reachable nodes once, ascending. Schedule uses only repaired DAG reachable nodes. Unaffected predecessors are assumed already satisfied. Unit-duration logical rounds, unlimited parallelism, no actual computation or threads. Every affected node appears in earliest safe batch. Output reports lost reachability from repair (original and repaired pair totals, number of changed source sets, per-source counts optional in separate evaluation evidence, not in official stdout). All vertices retained. See algorithms.
- Strict file format: first physical line contains exactly two nonnegative decimal usize tokens N M. Next M physical records each exactly two nonnegative decimal usize tokens u v; no interior blank or comments. Permit leading/trailing whitespace around tokens, LF/CRLF, trailing whitespace-only lines, no BOM required; use ASCII digits (reject plus/minus). Reject extra records/tokens, overflow, bad endpoint, duplicate identical edge. Accept 0 0. Duplicate policy is chosen simple-digraph interpretation, not stated explicitly. Parse input to create all N nodes. Never silently correct input. Resource limits: no silent truncation, no fixed assignment size cap, finite memory/recursive stack limitations documented; practical fallible allocation where feasible, not guaranteed for hostile inputs.
- Required executable exactly `cargo run --release -- graph1_simple_50.txt` and analogous second input from root; no hard-coding. No flags necessary. On wrong arity or malformed input, stderr and nonzero status. Stdout is deterministic plain text; buffered writer. No timing/absolute path in stdout; no progress text mixed with output. Output I/O errors propagate. Cargo diagnostics are stderr. File content order irrelevant after normalization.

## Output contract (approved refinement)
Header `DIRECTED GRAPH ANALYSIS`, `Nodes: N`, `Edges: M`, blank line; `CYCLE DETECTION`, `Simple cycles found: C`; `Graph is acyclic.` if zero, otherwise `Cycle i: u -> ... -> u` canonical lexicographic order. `CYCLE RESOLUTION` then `Policy: DFS back-edge removal`; `Removed edges: K` followed by indented `u -> v` ascending; `Remaining edges: M-K`, `Resolved graph is acyclic: yes`, `Original reachable pairs: X`, `Resolved reachable pairs: Y`, `Sources with changed reachable sets: Z`. Then `REFRESH SCHEDULES`, `Schedules are calculated on the resolved DAG.`. For source 0..N-1 output `Source: s`, each `  Step i: [a, b, ...]` starting at 1, or `  No dependent nodes.`; blank lines between sections and sources, final newline. Empty graph has no source records. Tests may parse exact labels; no numeric padding, sorted IDs. Human-friendly formatting refinements that don't change semantics should be documented; once integration tests freeze format, seek approval for changes. Example in algorithms doc. Report/output capture must describe graph repair accurately.

## Deferred / explicitly not required
Johnson production implementation, Tarjan production implementation, alternate storage, source-specific repair, weighted graphs, multigraphs, actual threads, visualization, network services, GUI, algorithm registry, reusable caches beyond topo, resource limit modes. Test-only comparison algorithms permitted. Generated graph full outputs are not explicitly mandatory; retain generated graphs and evidence for report. No artificial claim of scalability from two fixtures.

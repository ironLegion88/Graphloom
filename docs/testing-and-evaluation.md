# Verification and evaluation plan

Correctness first. All tests/benchmarks described here are PLANNED until executed on actual Rust implementation. Independent Python reference evidence already exists for supplied files; do not call it Rust output. Use `cargo test --workspace --all-targets` for tests and examples, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo build --workspace --release --locked`. At release verify from clean revision and pinned toolchain. Do not alter approved expectations to make tests pass. Use tests with exact results and property checks.

## Unit and integration test matrix
| ID | Fixture/check | Expected |
|---|---|---|
| G01 | N=0, one isolate, multiple isolates | all vertices present, no edges; invalid ID error |
| G02 | ordinary edge, reverse pair, loop | direction independent, loop legal, count exact |
| G03 | unsorted bulk + duplicate | sorted adjacency, duplicate bulk rejected |
| G04 | add duplicate/remove absent | Ok(false), no count change; invalid endpoints error |
| G05 | clone and mutate | original unchanged, count matches adjacency sum |
| I01 | valid CRLF, whitespace, trailing blank | accepted; exact header nodes |
| I02 | empty/missing header, bad tokens, negative/plus, overflow | structured error with context |
| I03 | too few/many records, extra tokens, interior blank | reject |
| I04 | endpoint >=N, N=0 with edge, duplicate | reject; 0 0 valid |
| I05 | missing file, I/O failure | structured source/diagnostic, nonzero CLI |
| C01 | empty, tree, diamond DAG | no cycles |
| C02 | self-loop, reverse pair, triangle | [u], [a,b], [a,b,c] respectively |
| C03 | overlapping cycles share node/edge | full canonical sets, no duplicates |
| C04 | SCC with loop and cycles; disconnected cyclic component, outgoing tail | singleton self-cycle inside SCC; tail not cyclic |
| C05 | complete digraph on 3 without loops | 3 two-node + 2 three-node cycles |
| C06 | both supplied inputs | exact sets and SCC membership in oracle, not just 5/26 |
| R01 | acyclic graph | zero removals, unchanged topology |
| R02 | cyclic graph incl loop | exact ascending DFS back edges; DAG with all nodes |
| R03 | original preservation, removal accounting | original equals pre-repair, retained edges subset, difference equals log |
| R04 | topo on cycle, valid graph | structured cyclic error; every vertex once and each edge forward |
| R05 | fixture determinism | ascending roots/neighbors; permuted input same removals |
| Q01 | isolate/sink, invalid source | empty affected set/schedule, invalid error |
| Q02 | chain, reverse pair, cycles, self-loop, multiple paths | reachable other IDs sorted and unique, no infinite loop |
| Q03 | star, diamond, shortcut s→a,s→b,a→b | star single wide batch; shared successor later; shortcut B after A |
| Q04 | unaffected predecessor u→b, s→b | b ready first; u not scheduled |
| Q05 | disconnected, deep chain, repaired SCC with outgoing edges | no unrelated vertices, depth exact, complete repaired reachability |
| Q06 | both inputs, every source | exact oracle batches; empty schedules explicitly printed |
| Q07 | schedule properties | completeness, uniqueness, edge order, earliest-level recurrence |
| N01 | generated structured >=50/40, disconnected + isolated + cyclic | exact sizes, known structural properties |
| N02 | random exact M and seeded reproducibility | same config/seed same graph, no duplicates, bounds checked |
| N03 | random DAG, impossible M, empty graph | acyclic, reject impossible, finite generation |
| E01 | required commands, no arguments/extra arguments | success with full valid file, invalid usage nonzero stderr |
| E02 | output formatting | cycle closing node, sorted removals, every source, deterministic byte output, trailing newline |
| E03 | output failure | propagate writer error, nonzero exit (unit fake writer sufficient) |

## Independent properties and oracles
- Exhaustive 0..3 labeled vertices incl loops (1+2+16+512 graphs), independent brute enumeration: for every subset/permutation of nodes anchored at min ID, verify every directed edge and closing edge; compare canonical sets, not another copy of same DFS. n=4 optional only if fast. Compare has_cycle vs Kahn success; compare SCC partitions via mutual BFS reachability for tiny graphs. For each repair verify retained edges, node count, acyclicity, removal accounting. For every source compare iterative DFS with BFS, schedule levels with affected-induced-subgraph batched Kahn. Tests can live in algorithms crate and reuse production graph as input but not production traversal for oracle logic.
- Property loops seeded on sparse random, random DAGs and targeted structures; small cyclic graphs for exhaustive enumeration. Assert edge invariants, determinism, exact reachability, no duplicate paths. No extra Rust proptest crate needed. Seeds fixed and failures retain input. Do not alter seed just to evade failure.
- `verification/oracle.py` independently uses NetworkX 3.6.1 simple_cycles, SCCs, descendants and topological_generations. Repair classification uses the mandated ascending DFS rule, separately implemented in Python; compare DAG validity, edge sets and full schedule arrays. It is reference, not substitute for Rust implementation. Regenerate to temp dir, compare JSON and input hashes; inspect any mismatch. CLI test parser or evaluation script must compare actual parsed cycles, removals, counts, sources, batches against JSON (including all IDs), not just count. NetworkX dev only; no graph crate in runtime.
- On a DAG, schedule union equals descendants(s) (excluding s). Disjoint batches; each edge with both endpoints affected orders earlier→later; include source step=0 for constraints. Recurrence level[v]=1+max(level[p] for reachable predecessors). Kahn batch frontier snapshot must defer newly ready nodes to next round. Use affected induced graph, not all indegrees. Validate independent coverage for every source incl isolates.

## Required provided graph reference (DERIVED, Python, not Rust)
| Metric | graph1 | graph2 |
|---|---:|---:|
| Nodes/edges | 50/65 | 300/492 |
| Isolated | 2 | 9 |
| Weak components | 4 | 15 |
| Loops | 1 | 4 |
| Cyclic SCCs/nodes | 4/11 | 13/82 |
| Simple cycles | 5 | 26 |
| Original other-reachable pairs | 721 | 12174 |
| Max other-reachable per source (original) | 37 | 228 |
| DFS removals | 5 | 21 |
| Repaired edges | 60 | 471 |
| Repaired other-reachable pairs | 648 | 11595 |
| Sources with changed reachable sets | 14 | 70 |
Exact memberships, hashes, cycles, removal edges and all-source Kahn schedules in `../verification/reference/`. Ascending DFS graph1 removals include 10→12, 14→18, 22→26, 33→36, 40→40; not the illustrative shared 18→10 deletion. This reflects traversal order and nonoptimal repair. The two graphs are sparse (2.60%/0.547% of V² possible edges incl loops); no inference of universal performance.

## Generated evaluation families
Structured mixed >=50 nodes >=40 edges: layered diamonds/shortcut, disconnected chain, ring/overlapping cycles, loop, isolates; design edges programmatically and document expected properties. Other fixtures chain, star/fan-out, layered DAG, disjoint rings. Random fixed-edge digraph (e.g. N=50,M=50, seed 42, loops allowed explicitly), random DAG (e.g. N=50,M=65, seed 43, loops forbidden), larger sparse DAG (e.g. N=300,M=492). Use parameterized construction with explicit seed and exact count; examples are proposed configurations, record actual selected cases before run. Ensure random directed sample actually exercises cycles; if not, retain it and add separate targeted injected case, not cherry-pick. Avoid large dense cyclic enumerations; optional small dense (<=5 nodes) feasible. Graph families vary size, sparsity, SCC size, degree distribution, depth/width, disconnectedness. Save generated files and versioned configuration. Original requirement applies to large generated examples, not every tiny test.

## Benchmark protocol (D49)
Use release binary/examples, `std::time::Instant`, warm-ups then repeated trials (e.g. 3 warmups, >=11 measured iterations; choose and freeze actual parameters before measuring), batch tiny operations to reduce timer noise, `std::hint::black_box` for relevant input/results. Measure parsing/construction, existence, SCC, enumeration, repair, DAG validation (avoid double-counting if repair includes validation), single-source reachability and scheduling, all-source computation, output formatting separately (buffer sink or in-memory output; label whether disk/terminal included). Record actual phase boundaries, repeat count, min/median/max, graph V/E/C/SCC metrics, source(s), compiler version, OS/CPU, build profile, commit, input hashes, seeds and raw values. No compilation time, no artificial speed claims. For each graph, repair summary and schedule stats (max batches, max batch width, total affected pairs) can be derived from raw output. Compare theoretical alternatives only unless explicitly implemented/tested. If bench slow, record workload skipped with reason, not silent truncation; official runs must complete. Avoid uncontrolled dense cycle workload; all-source on 100k nodes inappropriate due quadratic scan/output. No need for Criterion now. Report limitations and actual noise; do not infer significance from few repeated runs.

## Verification gates
Task local tests + fmt/clippy relevant; separate REV and QA gates per `agent-workflow.md`; integration full workspace checks; T08 additional integrated independent QA; T09 final actual output + reference comparison; T10 report audit; T11 unpack and rerun. Evidence labels PLANNED, IMPLEMENTED, VERIFIED, MEASURED, DERIVED, THEORETICAL, ESTIMATE, HYPOTHESIS (not interchangeable). A benchmark cannot prove correctness; oracle matching is not a proof for arbitrary graphs; proofs in algorithms.md. Keep failure logs if material to conclusions.

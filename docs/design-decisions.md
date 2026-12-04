# Design register — approved assignment choices D01–D50

The project owner accepted the original recommendations, except D01-C (workspace). The later general-purpose recommendations were *not* selected for v1. All alternatives below are theoretical unless evaluation later establishes that they were implemented/tested. Preserve numbering; add dated superseding records only with approval. Mandatory requirements in `specification.md`; these are implementation choices and their consequences. Notation V, E, degree d, cycles C, total cycle length L, examined search prefixes Q, removed edges K. Standard asymptotic bounds exclude returned output unless stated. Complexity for a collection depends on operations and representation; no measured allocation claims. Generalized arbitrary topology, not a solution hard-coded to two graphs; assignment-scale efficiency and simplicity prioritized.

## Representation and ownership

### D01 — Workspace: C (override)
- A: monolithic main.rs; minimal setup, poor reuse/test isolation.
- B: single library+binary package; simple, reusable, lower build/config overhead but less explicit future component separation.
- **C: multi-crate workspace** (core, algorithms, CLI). Strong package-level dependency boundaries and future platform expansion; some Cargo/configuration and cross-crate API overhead. Preserve root CLI via default-members. No speculative future crates.
- D: library-only + examples; reusable but no default executable as required.

### D02 — Representation: B
| Alt | Storage | Neighbor scan | Membership | Add/delete | Rationale |
|---|---|---|---|---|---|
| A matrix | O(V²) | O(V) | O(1) | O(1) | excellent dense lookup, poor sparse traversal; explicit bit packing reduces constants |
| **B vector adjacency** | O(V+E) | O(d) | O(log d) sorted | O(d) shifting | low degree, contiguous neighbors, simple owned IDs and mutable graph |
| C hash adjacency | O(V+E) | capacity-dependent | expected O(1) | expected O(1) | faster membership/mutation at high degrees, allocation/hash overhead, nondeterministic |
| D edge list | O(E) + N | O(E) | O(E) | append amortized O(1), deletion O(E) | compact storage, traversal up to O(VE) |
| E CSR | O(V+E) | O(d) | O(log d) sorted | O(V+E) worst | compact/cache-efficient static graph, awkward mutation |
| F B-tree neighbors | O(V+E) | O(d) | O(log d) | O(log d) | sorted unique, more node overhead/indirection |
Vector list traversal O(V+E), both fixtures sparse. Matrix traversal O(V²). 64-bit illustrative exact-capacity list bytes 24V+8E (1720/11136), CSR 8(V+1+E) (928/6344), flat byte matrix V² (2500/90000), explicit packed ceil(V²/8) (313/11250), edge list 16E (1040/7872); exclude allocator/outer metadata/capacity. Rust Vec<bool> is not automatically bit packed. Dense/static alternatives remain future experiments.

### D03 — Node ID: A
**A usize alias** directly indexes vectors, native count type, platform width; alias not distinct type. B u32 smaller fixed width, conversions/limits. C u16 compact but artificial 65,536-ID limit. D String supports labels, hash/allocation overhead. E usize newtype distinguishes IDs at compile time but conversions/accessors. Assignment contiguous IDs favor A; future newtype/label mapping possible. All numeric IDs O(1) copies.

### D04 — Node/edge objects: A plus Edge value
**A implicit vertices by index, adjacency destinations** avoids redundant ID/payload; use explicit Copy Edge for transfers/diagnostics, not primary storage. B explicit Node/Edge objects intuitive metadata but redundant IDs and more storage. C generic node/edge payloads reusable weighted graph but adds type bounds and irrelevant state. All adjacency variants O(V+E), different constants.

### D05 — Directional adjacency: D
A outgoing only, predecessor scan O(V+E). B permanent outgoing+incoming O(V+2E) plus vector headers, predecessor O(d-), synchronized mutation. C cached indegree O(V), fast global counts but not individual predecessors or affected counts. **D outgoing plus temporary transpose** O(V+E) time/space when Kosaraju needs it, single persistent invariant. Scheduler uses outgoing edges; no permanent transpose.

### D06 — Order/uniqueness: C
A unsorted Vec amortized O(1) append, O(d) lookup, order depends input. B sorted Vec O(d) insertion, O(log d) lookup, deterministic. **C append in bulk then normalize**, O(sum d log d) worst sorting + O(E) validation, then maintain sorted invariant, reject duplicates (D39). Already sorted lists can skip sort. D hash sets expected O(1), iteration nondeterministic; E BTreeSet O(log d) updates deterministic but overhead. Low degree and reproducibility favor C.

### D07 — Counts: C
A derive both, V O(1), E O(V); B cache both O(1), redundant vertex count; **C adjacency.len + cached edge_count** both O(1) with one invariant, mutation increments only on success. Cache bug risk mitigated by private fields/tests.

### D08 — Traversal state: A
**A indexed Vec<bool>/Vec<enum>/Vec<usize>/Vec<Option<usize>>** O(V) storage, O(1) lookup, local to operation. B hash maps/sets expected O(1) with overhead, arbitrary IDs. C BTree O(log V) ordered. D packed bitsets O(V) bits, custom bit operations. E persistent node state O(V) but stale state/forced mutation. Use Vec stacks, VecDeque FIFO; no persistent visited flags.

### D09 — Graph mutability: B
A permanently mutable flexible but accidental topology change; **B controlled mutation during build, read-only analysis**, separate repair output. C full builder+immutable+type-state DAG stronger but more types; small Dag wrapper separately approved D36. D interior mutability runtime borrow/locking burden. No interior mutability. Rust fields not independently `mut`; permissions come from binding/reference/visibility.

### D10 — Ownership: A
**A graph owns indexed vectors** O(V+E), no pointer cycles or lifetime entanglement. B Box per node safe but extra indirection, edges still need IDs. C Rc<RefCell<Node>> runtime checks, strong cycles can leak. D Arc/locks overhead, synchronization and potential strong-cycle leaks. E borrowed node references difficult cyclic construction/mutation and lifetime constraints. No `unsafe` or manual memory management. IDs Copy; Vec RAII.

### D11 — API borrowing: B+C
A consume Graph avoids aliasing but loses caller reuse. **B &Graph / &impl Digraph for analysis** no copy; **C &mut Graph for explicit topology edits** exclusive. D clone internally O(V+E), only deliberate one-time repair acceptable; E borrowed results reduce copies but lifetime-couple. Owned derived results; original graph retained.

### D12 — Lifetimes: A
**A owned graph/results, borrowed neighbor slices** elided to &self, no persistent explicit lifetime parameter. B borrowed views can save allocation but constrain mutation/lifetime. C Arc shared long-lived concurrency unnecessary. D caller-owned workspaces reduce repeated allocation at cost of borrowing/API complexity; defer. Node IDs cheap Copy.

### D13 — Mutability discipline: B
A mutable wherever convenient weaker reasoning; **B default immutable, only evolving state mutable**, explicit inventory in contracts; C interior mutability hides state and incurs checks/synchronization. Graph shared read-only; path/visited/queue/levels mutate locally. Every actual local binding justified at implementation review; Rust struct fields do not carry individual mut qualifiers.

## Cycle analysis and resolution

### D14 — Existence: A
**A three-color DFS** O(V+E), O(V), gray back edge proves cycle; self-loop included; witness possible, not all cycles. B Kahn O(V+E)/O(V), failure detects cycle but residual vertices may be downstream, used for independent DAG validation. C SCC O(V+E) detects via nontrivial component or loop, useful preprocessing. D full enumeration may be exponentially more expensive. Don't run all redundantly; expose standalone DFS.

### D15 — SCC: B
A none: canonical search explores many acyclic paths. **B Kosaraju** O(V+E) two DFS and transpose, O(V+E) aux; easy to reason/test, extra graph memory modest at assignment scale. C Tarjan O(V+E), O(V) aux, low-link logic more subtle, no transpose. D Gabow same bounds, two stacks, less familiar. Account for optional result sorting separately. Future compare.

### D16 — Complete enumeration: C
A DFS back-edge witness enumeration O(V+E+reported length), O(V) aux, incomplete for overlapping cycles. B minimum-ID canonical DFS O(V+Q+L), O(V) aux, complete but may explore acyclic path explosion. **C SCC-restricted canonical DFS** O(V+E+Q_scc+L) plus optional result sort, O(V+E) aux plus O(L) output; prunes unrelated DAG paths, simple proof, still exponential/factorial worst-case. D Johnson O((V+E)(C+1)) and O(V+E) aux (output excluded; self-loop adaptation), stronger output-sensitive bound, blocking/unblocking complexity. Fixtures 5/26 cycles, cyclic components at most 27 nodes; C chosen for assignment not universally optimal. No artificial cap, no claims of polynomial complete enumeration. Johnson future. Source for theoretical bound: D. B. Johnson, Finding All the Elementary Circuits of a Directed Graph (1975), DOI 10.1137/0204007; verify before report citation.

### D17 — Traversal implementation: C
A recursion concise, O(V) call stack, overflow at extreme depth. B explicit frame stack O(V) aux, more state bookkeeping but safer depth handling; marking/exit semantics essential. **C hybrid**, recursive where clarity matters (SCC, canonical DFS, back-edge DFS), iterative simple reachability. No promise for arbitrarily deep inputs. Future iterative implementations.

### D18 — Cycle identity/storage: B
A raw paths duplicate rotations. **B canonical min-ID first, Vec<Cycle>**, each node once, closure added in print; O(L) storage; sorted lex order O(VC log C) worst if sorting. C HashSet<Vec> O(k) hash per cycle, uniqueness extra memory/order. D BTreeSet O(k log C), ordered. E stream avoids retained output but complicates stable ordering/testing; future. Reverse direction generally distinct. Singleton [u] prints u→u.

### D19 — Cyclic graph policy: B
A reject preserves semantics, cannot provide required schedules for supplied cyclic files. **B global edge removal** one DAG, all nodes and consistent query semantics, loses dependencies/reachability. C partial schedule keeps edges; cyclic/blocked regions excluded and diagnostics necessary. D SCC condensation O(V+E) preserves component reachability but no node order inside SCC absent atomic/fixed-point semantics. E source-specific DFS repair preserves each source's reachable set, but varying graph per query, extra O(V(V+E)) work before scheduling. B explicitly allowed by evaluation, label repaired-DAG semantics. No global DAG preserves mutual reachability of distinct cyclic nodes.

### D20 — Edge removal: A
**A remove all DFS back edges** O(V+E) classify/reconstruct (plus K sorting), O(V+K) classification aux, deterministic, proof of DAG; not minimal, traversal-order dependent. B one edge per enumerated unbroken cycle at least O(L), depends on complete cycles and order, may delete excess. C greedy max cycle coverage O(K(L+E)) simple recomputation, O(E+C) extra, often fewer deletions but not optimal/minimum lost reachability. D remove all internal SCC edges O(V+E), destructive. E retain only increasing ID edges O(V+E), deletes legitimate acyclic edges. F minimum feedback arc set generally NP-hard; minimal deletions != optimal semantic preservation. Verify actual deletion set from deterministic traversal, don't assume particular shared edge. Future compare policies.

### D21 — Original preservation: D
A in-place with removal log O(K) extra, original lost unless restored; B clone once + mutate O(V+E) additional graph, easy but repeated shifts; C filter view O(K/E) markers, every traversal must respect it; **D construct new graph from retained edges** O(V+E) extra, linear reconstruction with sorted input, original preserved. Small assignment graphs make memory cost modest.

### D22 — Repair transparency: C
A only cycles/schedules hides deletions. B also removed edges reveals policy. **C plus original/repaired reachable pair totals and changed source count** O(V(V+E)) worst repeated traversals, O(V) per-query state; quantifies consequence. D multiple policies/schedules large output/confusing. Report counts and no semantics-preservation claim; no multiple production repair policies in v1.

## Reachability and scheduling

### D23 — Direction/source: A+C
**A u→v means v depends on u**, follow outgoing; B inverse follows incoming, conflicts with reachability framing. **C exclude changed source**, already completed at step 0; D include explicit step zero as metadata optional, E refresh source as normal step misrepresents initial event. Even source on original cycle excluded from standalone reachable-other result. Assumption explicit.

### D24 — Reachability: A
**A iterative DFS** O(V+E_s) including flags and scan, O(V) aux. B BFS same bound, useful for shortest distances not scheduling; test oracle. C closure repeated traversals O(V(V+E)) or Floyd O(V³), O(V²) space, fast O(1) membership but unnecessary. D DAG bitset DP O((V+E)ceil(V/w)) time and O(V ceil(V/w)) space, useful many queries but not schedules alone. DFS straightforward for generalized graph.

### D25 — Batching semantics: D (C equivalent)
A BFS shortest distance invalid when direct and longer path exist. B arbitrary topological order valid sequential but no parallel grouping. C process ready affected frontier as batch, valid earliest levels. **D longest path from source in DAG**, valid earliest levels, proof in algorithms. E weighted critical-path scheduling needs durations absent from assignment. Unit-duration logical rounds, no resource caps. C test reference.

### D26 — Unaffected predecessors: B
A require all predecessors refresh may falsely block. **B only affected predecessor dependencies**; unaffected values available. C refresh all graph wastes work. D explicitly track unaffected as satisfied equivalent to B with bookkeeping. For source itself assume already complete; no dependency violation among affected nodes.

### D27 — Scheduling: B
A per-source reachable subgraph + batched Kahn O(V+E_s)/O(V), intuitive readiness, recomputes affected indegree. **B cache global topo then longest-path level propagation** O(V+E) once, O(V+E_s) per source, O(V) workspace, combines reachability and schedule, full topo scan even isolated source. C per-source DFS postorder+levels same bound, avoids global traversal but repeats sorting. D all-source level matrix/cache up to O(V²) storage, same broad total work, useful frequent repeated queries but invalidation. All-source B O(V²+sum E_s) plus formatting; test Kahn equivalence. No empirical comparisons unless actually measured.

### D28 — Schedule storage: A + temporary C
**A Vec<Vec<NodeId>>** O(r+b), step index implicit, natural batch printing; B explicit Batch struct same order redundant metadata; C indexed Vec<Option<usize>> O(V), good workspace but regroup for output; D BTreeMap O(log b) insertion unnecessary sparse steps; E flat offsets O(r+b), allocation efficient more complex. Ascending ID scan constructs sorted batches. Source metadata explicit.

### D29 — Caching: B+E
A repeat global analysis each source unnecessary. **B cache immutable topo**, **E stream each schedule** working O(V+E) excluding stored cycles/original/repair constants, avoids all schedules O(V²). C reusable mutable buffers reduce allocations but added API complexity. D cache all schedules fast lookup, potentially quadratic. Results printed once for assignment. Streaming does not reduce output size.

### D30 — Threads: A
**A sequential analysis, logical parallel batches** exactly assignment goal. B std threads for independent source queries overhead/reordering; C Rayon easier parallelism but dependency; D execute refresh threads no workload to run. Immutable graph supports future shared reads without locks. No actual parallel speedup claim.

## Interfaces and Rust design

### D31 — Trait: B
A concrete Graph only simple but limited reuse/trait requirement. **B read-only Digraph returning slices**, minimal static interface, contiguous ID contract; alternative matrix/hash may need adaptation. C read+mutable traits capabilities explicit but unused abstractions. D generic iterator/associated type supports many representations, more signatures/lifetimes/dispatch complexity. Slice-based v1 deliberately optimized for vector/CSR, future design change possible.

### D32 — Dispatch: B
A concrete &Graph no abstraction. **B static generic &impl Digraph** monomorphized, possible inline, compile/code-size overhead. C &dyn Digraph runtime selection and indirect calls. D enum dispatch closed set, modify enum to extend. No runtime representation selection now.

### D33 — Trait derives: B
A derive every possible trait may imply inappropriate semantics/cost; **B selective** Debug/Clone graph, Copy+Eq+Hash+Ord Edge, Debug/Clone/Eq result values, Debug/Display/Error structured errors; C manual all boilerplate. Graph Clone O(V+E), cannot Copy. See contracts.

### D34 — API organization: C
A all Graph methods discoverable but tightly coupled. B all free functions separate but basic topology less encapsulated. **C graph methods for representation, free analysis module functions** clear responsibilities across workspace. D algorithm objects unnecessary for mostly stateless logic. See contracts.

### D35 — Encapsulation: B
A public adjacency/counters breaks invariants; **B private fields + controlled accessors** enforce range, uniqueness, order, count, fixed nodes. C full builder/type-state stronger but extra lifecycle. Public trait implementers must obey contract. No unrestricted &mut slice.

### D36 — DAG validation: C
A raw Graph everywhere can schedule cycles inadvertently; B validate every query O(V+E) repeated. **C immutable validated Dag owns graph+topo**, O(V+E) one check, no mutable exposure, no lifetime parameter. D generic type-state overengineering. Algorithm crate owns Dag to avoid dependency cycle.

## I/O and errors

### D37 — Parser: B
A read full file then split O(B) space/time, simple but line diagnostics harder. **B buffered line-by-line** O(B) time, buffer O(max line length), precise physical line diagnostics; graph staging additional O(V+E). C custom byte parser O(B), low buffers but complexity. BufRead injectable tests. B byte count here, not batch count.

### D38 — Strictness: B
A strictly rigid whitespace unnecessarily rejects harmless formatting. **B whitespace tolerant, semantically strict**, exact header/records and endpoints, accepts CRLF/trailing blanks, rejects interior blanks, invalid token, overflow, wrong count; 0 0 valid. C skip invalid records silently changes graph. D infer N from edges loses isolates. Fallible allocation where feasible; hostile inputs not fully guaranteed.

### D39 — Duplicates: A
**A reject identical duplicate records**, graph mathematical edge set, explicit policy; supplied no duplicates. B normalize with diagnostic and separate declared/unique count, flexible. C multigraph parallel arcs complicate cycle identity and in-degrees. D silent dedup hides discrepancy. API add duplicate no-op Ok(false), parser rejects duplicate records. Opposite directions and loops legal.

### D40 — Errors: C
A panic/unwrap unacceptable expected input errors. B Result<T,String> simple but no structured inspection/source. **C small custom error enums** std Display/Error, precise and testable, boilerplate acceptable. D thiserror/anyhow convenience external dependency not needed. stderr/nonzero, I/O propagate, debug_assert not public validation.

### D41 — CLI: A
**A one positional file path** exact required root Cargo command, std args_os, usage error otherwise. B optional flags flexible but complexity. C Clap subcommands extra dependency. D interactive menu incompatible required workflow. Separate examples for generators/bench. Workspace default-member configuration required.

### D42 — Output: A
**A deterministic plain text** meets full .txt requirement. B JSON machine-readable but nested/verbose, serialization; C CSV poor nesting; D optional structured export future. Sorted cycles/removed edges/batches, sources ascending, no runtime measurements in output; buffered, stream, no trimming. Output cost at least bytes emitted.

## Generation and verification

### D43 — Structured graphs: B
A manual large file limited repeatability. **B programmatic families** O(V+E) typical construction plus normalization, reproducible property-specific fixtures. C general parameter framework beyond scope. At least one mixed structured graph >=50/40, other chain/layered/diamond/ring/disconnected families support testing/bench. Small unit fixtures need not meet minimum.

### D44 — Random model: B+C (+D targeted)
A G(n,p) O(V²), expected edge count not exact; loops optional. **B G(n,m)** distinct sampled ordered pairs, sparse expected near O(E), near saturation rejection poor; validate feasible M; **C random DAG** random permutation + forward edges, guaranteed DAG, schedule tests. D inject specific loops/cycles/connectivity targeted coverage, not unbiased standard random sample. Use D for tests. Avoid uncontrolled dense cycle enumeration. Document seeds, edge/loop policy, graph size.

### D45 — RNG: C
A custom PRNG std-only educational, quality/bounded sampling/repro risk. B rand with unspecified default seeded implementation may change. **C explicit seeded generator** e.g. ChaCha with compatible pinned rand/rand_chacha, lockfile + saved input; dependency overhead only generation. D nondeterministic irreproducible. Do not assume seed alone guarantees future crate-version equivalence.

### D46 — Dependencies: B
A std-only custom RNG possible; **B core/algorithms/evaluator std-only, approved external RNG for generation** (dev dependency when possible). C proptest/Criterion optional later, avoid extra crates for v1 (manual property loops and Instant). D petgraph delegates assignment central objective, avoid in Rust runtime. E broad clap/serde/rayon/thiserror framework unnecessary. Python NetworkX development-only external oracle, not Cargo/runtime. Check version/license in bootstrap. Any new dependency ask first.

### D47 — Testing: C
A supplied files only insufficient. B unit/integration standard Cargo foundation. **C plus property-style/differential checks**, generated graphs and independent algorithms; no need for property crate. D exhaustive large graphs infeasible. Test coverage across representation, parser, cycles, repair, reachability, scheduling, generators, CLI. Don't weaken oracle to fit implementation.

### D48 — Independent verification: B+C (+D small)
A manual small examples insufficient alone. **B independent algorithms** Kahn vs DFS, BFS vs DFS, affected Kahn vs longest path; **C NetworkX external oracle** compare full sets/schedules, not only counts. D exhaustive small graphs 2^(n²) incl loops (2 nodes 16, 3 nodes 512, 4 nodes 65536); run through n=3, n=4 optional if cheap. Independent brute permutations canonical enumeration for tiny graphs. No Rust runtime dependency.

### D49 — Timing: B
A none weak evidence; **B std Instant repeated release-mode runs**, warm-up, median and range/sample count, separate parse/analysis/output, black_box if needed, record machine/toolchain/seeds, no compilation. C Criterion stats tooling optional later. D deep profiling beyond assignment. Test graph size/structure variation, not just supplied. Don't treat timings as theoretical bounds, don't claim unimplemented alternative measured.

### D50 — Resource limits: A
**A complete enumeration default, no silent caps**, meets full output, may exhaust time/memory/stack on arbitrary graphs. B fixed cap violates completeness; C explicit optional limits useful future with incomplete status; D streaming cycle enumeration reduces retained memory but total factorial output unavoidable. Bench harness may explicitly avoid unsafe workloads or time out and label incomplete, never official truncation. Future iterative/streaming/limits.

## Dependencies among decisions
D02/03/06 constrain trait D31 and traversal determinism; D05↔D15; D14↔D20; D15↔D16; D16↔D18; D19 determines D20–22 and repaired-Dag semantics; D23/25/26 govern D27; D27↔D29/D36; D38/39 govern D35/D40; D44/45↔D46; D01 default member↔D41; D42/50↔official outputs. Revisit only by explicit decision record. Major report should compare options in narrative groups, with full detailed decision register as appendix or supporting artifact, rather than implying all choices are mandatory or empirically tested.

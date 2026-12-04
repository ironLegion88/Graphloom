# Workspace, interfaces and Rust contracts

Approved assignment architecture; refinements reconcile D01-C with original recommendations. Use neutral crate names. Virtual workspace root with resolver matching chosen Rust edition (2024/resolver 3 if supported, otherwise record choice); `members = ["crates/graph-core", "crates/graph-algorithms", "crates/graph-cli"]`, `default-members = ["crates/graph-cli"]`. CLI crate has one default bin `graph-cli` and a small library for reusable parser/output/generator interfaces. `default-run = "graph-cli"` if needed. Root `cargo run --release -- FILE` must work without `-p` and workspace-wide commands use `--workspace`. Path dependencies only within workspace. No extra future crates. Core and algorithms are std-only; generator RNG in CLI dev-dependencies if only used by example/tests; no RNG in production evaluator. Pin actual stable toolchain and Cargo.lock in M00; verify local and CI agree. No guessed future version.

```mermaid
flowchart TD
    CLI[graph-cli: main, input, output] --> ALG[graph-algorithms: analysis and DAG]
    CLI --> CORE[graph-core: types and trait]
    ALG --> CORE
    GEN[CLI examples: generation and benchmarks] --> CORE
    GEN --> ALG
```

## Core `graph-core`
Signatures below are binding contracts; method placement and exact error variant names may be refined if semantics remain unchanged. All public APIs document invariants, return and error meanings; no unsafe.

```rust
pub type NodeId = usize;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge { pub from: NodeId, pub to: NodeId }
#[derive(Debug, Clone)]
pub struct Graph { adjacency: Vec<Vec<NodeId>>, edge_count: usize }
pub trait Digraph {
    fn node_count(&self) -> usize;
    fn edge_count(&self) -> usize;
    fn neighbors(&self, node: NodeId) -> Option<&[NodeId]>;
}
impl Graph {
    pub fn new(node_count: usize) -> Self; // empty edges, all vertices
    pub fn from_edges(node_count: usize, edges: impl IntoIterator<Item=Edge>) -> Result<Self, GraphError>;
    pub fn node_count(&self) -> usize;
    pub fn edge_count(&self) -> usize;
    pub fn neighbors(&self, node: NodeId) -> Option<&[NodeId]>;
    pub fn has_edge(&self, from: NodeId, to: NodeId) -> Result<bool, GraphError>;
    pub fn add_edge(&mut self, edge: Edge) -> Result<bool, GraphError>;
    pub fn remove_edge(&mut self, edge: Edge) -> Result<bool, GraphError>;
}
// Graph implements Digraph (delegate to inherent accessors).
```
These declarations are API sketches, not compilable source. `GraphError` implements Debug, Display, Error; invalid endpoint (id/count), duplicate (bulk), overflow/allocation error when fallible path available. new is conventional infallible constructor for known modest inputs; parser may use a fallible internal constructor/bulk path. `from_edges` appends per source, validates endpoints, sorts if necessary (skip sort for already monotonic lists), rejects duplicate records, derives cached count. `add_edge` binary search + insert; duplicate returns Ok(false), no mutation. `remove_edge` binary search + remove; missing returns Ok(false), no mutation. Both check endpoints first and update cached count only on change. Invalid neighbor returns None; no public mutable slice. Public Edge is a value, not graph storage. Node IDs fixed after construction; no node insert/delete. Trait contract: contiguous IDs, stable node/edge counts during shared analysis, neighbors for valid IDs always Some slice, sorted strictly ascending and in range; sum of lengths matches edge_count. Lawful external impls responsible for this contract; no unsafe or claimed panic-proof malicious implementations. D31-B deliberately slice-based (future matrix/hash adapters may need new trait).

## Algorithms `graph-algorithms`
Modules `cycles`, `scc`, `resolution`, `reachability`, `topology`, `scheduling`, `dag`, `error`. Re-export stable public names from crate root. Core has no algorithm dependency. `AnalysisError` (Debug, Display, Error): invalid source, cyclic graph for topological validation, internal invariant failure, wrapped GraphError; use `From` only where useful. Do not use errors to silently truncate.

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle { nodes: Vec<NodeId> }
impl Cycle { pub fn nodes(&self) -> &[NodeId]; }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshSchedule { source: NodeId, batches: Vec<Vec<NodeId>> }
impl RefreshSchedule {
    pub fn source(&self) -> NodeId;
    pub fn batches(&self) -> &[Vec<NodeId>];
}
#[derive(Debug)]
pub struct Dag { graph: Graph, topological_order: Vec<NodeId> }
impl Dag {
    pub fn try_new(graph: Graph) -> Result<Self, AnalysisError>;
    pub fn graph(&self) -> &Graph;
    pub fn topological_order(&self) -> &[NodeId];
}
#[derive(Debug)]
pub struct CycleResolution { dag: Dag, removed_edges: Vec<Edge> }
impl CycleResolution {
    pub fn dag(&self) -> &Dag;
    pub fn removed_edges(&self) -> &[Edge];
}
pub fn has_cycle(graph: &impl Digraph) -> bool;
pub fn strongly_connected_components(graph: &impl Digraph) -> Vec<Vec<NodeId>>;
pub fn enumerate_cycles(graph: &impl Digraph) -> Vec<Cycle>;
pub fn topological_order(graph: &impl Digraph) -> Result<Vec<NodeId>, AnalysisError>;
pub fn resolve_cycles(graph: &Graph) -> Result<CycleResolution, AnalysisError>;
pub fn reachable_from(graph: &impl Digraph, source: NodeId) -> Result<Vec<NodeId>, AnalysisError>;
pub fn refresh_schedule(dag: &Dag, source: NodeId) -> Result<RefreshSchedule, AnalysisError>;
```
No `pub` constructors for arbitrary Cycle, RefreshSchedule or cached Dag contents; construction stays algorithm-local. Dag validates once using Kahn; never expose &mut Graph. All analyses borrow, outputs own IDs and vectors. `resolve_cycles` returns separate owned Dag; original preserved even acyclic. Deterministic cycle order lexicographic, SCC member lists ascending and SCC list ordered by min member (sorting cost accounted for or use deterministic ID scan to assemble); topological order FIFO with ascending initial ready nodes and sorted neighbors, no priority heap required. Back-edge record sorted lexicographically for output. `reachable_from` excludes source in all graphs, sorted via indexed flags. Source out of range errors. Schedule sorted per batch by ID. No static/global algorithm state.

## CLI `graph-cli`
`src/lib.rs` for `input`, `output`; `src/main.rs` handles `args_os` arity (one file) and `ExitCode`. `parse_graph(reader: impl BufRead) -> Result<Graph, ParseError>` and `load_graph(path: impl AsRef<Path>) -> Result<Graph, LoadError>`; structured errors with physical line and source where useful, `io::Error` retained as source. Use buffered file read, parse exact line records; stage edges or bulk construct; no full input string needed. `write_schedule(writer: &mut impl Write, schedule: &RefreshSchedule) -> io::Result<()>`, `write_analysis(writer: &mut impl Write, graph: &Graph) -> Result<(), CliError>` or equivalent orchestration in main. Reuse one repair/Dag. Compare original and repaired reachability per source with fresh workspace; stream each schedule, do not accumulate all. It is acceptable to compute aggregate repair diagnostics before printing schedules (one extra pass or accumulate summary first). Explicitly flush writer; propagate I/O errors. No unrequested output JSON in CLI. Examples `generate_graphs.rs` and `benchmark.rs` (and generation module usable from examples/tests); RNG dependencies confined to CLI dev build; `cargo run -p graph-cli --example generate_graphs -- ...` documented at M06. Generation API need not be public core API; use fixed parameters + seed, output files documented. Report scripts external, not runtime.

## Ownership, mutability and lifetimes
| Object/field | Owner/type | Mutable when / why |
|---|---|---|
| graph adjacency | Graph owns Vec<Vec<usize>> | private only during construction/controlled add/remove |
| edge_count | Graph usize | only on successful actual topology changes |
| source, node ids, parsed N/M | copied usize | immutable local bindings |
| Edge fields | Copy value | no mutable reference retained by Graph; change local value only if needed |
| Cycle nodes | owned Vec | local path cloned when found, result read-only |
| SCC lists, transpose | algorithm-owned vectors | mutate during traversal/build then read-only |
| VisitState | Copy enum White/Gray/Black | vector entries update; node parameter immutable |
| DFS stack/path/color/finish order | local vectors | push/pop/update; reset between runs |
| canonical start / component id | copied usize | fixed per DFS search |
| reachability flags and stack | local vectors | mark on push, pop while traversing |
| indegree and ready queue | local Vec/VecDeque | decrement, enqueue at zero |
| level | Vec<Option<usize>> | update max in topo traversal |
| batches | Vec<Vec<NodeId>> | fill ascending ID order, then read-only |
| Dag graph + topo | owned by Dag | built once; shared access only |
| CycleResolution removed edges | owned Vec<Edge> | collect then read-only |
| reader/writer / RNG | owned or &mut borrowed | state advances during I/O/generation |
| original graph in CLI | immutable binding after parse | shared read-only analysis |
| generated builder | owned Graph/edge staging | mutate during construction only |

Fields cannot be declared `mut` individually in Rust; binding/reference controls mutation. Graph owns vectors; IDs are not references, so mathematical cycles do not create ownership cycles. No Rc/RefCell/Arc/locks/raw pointers, self-referential structures, explicit node lifetimes or manual free. `neighbors` slice lifetime elided to &self; outputs don't borrow graph. Recursion only where clarity warrants and stack depth documented; reachability iterative. Std errors use `Result`, no unwrap on user input; internal `expect` only documented proven invariants and tests. Derive only semantically justified traits (Edge Copy; Graph Clone not Copy). Static `&impl Digraph`, no trait object machinery. No global mutable state. Review actual code against this inventory during report; don't claim a variable exists if implementation differs.

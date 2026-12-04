# Handoff — T04 Cycle repair and validated DAG

- Task/issue/PR: T04 / GitHub issue `#10` / PR pending
- State: implemented
- Branch, HEAD, base revision, dirty state: `feat/10-cycle-repair-dag`, implementation commit `17806f8` (base `dfee512`), clean after handoff commit
- Scope and approved decisions: D19-B (global edge removal), D20-A (deterministic ascending DFS back-edge removal), D21-D (separate repaired graph construction preserving original), D22-C (repair transparency; reachability summaries deferred to T05/T07), D36-C (immutable validated `Dag` owning graph + cached Kahn topological order).
- Actual changes and paths/symbols:
  - `crates/graph-algorithms/src/topology.rs`: `topological_order(graph: &impl Digraph) -> Result<Vec<NodeId>, AnalysisError>` (Kahn FIFO `VecDeque`, ascending initial ready nodes `0..n`, sorted neighbors, `AnalysisError::CyclicGraph` on residual vertices).
  - `crates/graph-algorithms/src/dag.rs`: `Dag` (`try_new(graph: Graph) -> Result<Self, AnalysisError>`, `graph(&self) -> &Graph`, `topological_order(&self) -> &[NodeId]`, no `&mut Graph` exposure, no unchecked constructor).
  - `crates/graph-algorithms/src/resolution.rs`: `CycleResolution` (`dag(&self) -> &Dag`, `removed_edges(&self) -> &[Edge]`), `resolve_cycles(graph: &Graph) -> Result<CycleResolution, AnalysisError>` (deterministic ascending `0..n` DFS back-edge classifier with `VisitState`, separate `Graph` reconstruction, lexicographically sorted `removed_edges`, semantic loss documentation).
  - `crates/graph-algorithms/src/lib.rs`: module declarations and re-exports for `Dag`, `CycleResolution`, `topological_order`, `resolve_cycles`.
  - `crates/graph-algorithms/tests/repair_and_dag.rs`: 6 integration tests covering `verification/reference/graph1_simple_50.json` (5 removed edges), `verification/reference/graph2_complex_300.json` (21 removed edges), original graph preservation, acyclic/self-loop/empty/isolate cases, subgraph/removal invariants, `Dag::try_new` rejection, and topological order validity.
  - `docs/repository-map.md`: updated Algorithms row with T04 modules, symbols, and test path.
- Exact verification commands, results/exit status and evidence paths:
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0
  - `cargo test --workspace --all-targets --locked`: exit 0 (`graph-core`: 2 unit + 8 integration passed; `graph-algorithms`: 8 `cycle_analysis` + 6 `repair_and_dag` passed; `graph-cli`: 1 `cli_smoke` + 17 `input_parser` passed)
  - `cargo build --workspace --release --locked`: exit 0
- Known limitations / failed approaches / unresolved blockers:
  - `resolve_cycles` uses recursive DFS (call-stack depth bounded by `node_count()`, documented in rustdoc); not a minimum feedback arc set.
  - Original vs. repaired reachability summaries are deferred to T05/T07.
- Deviations or pending approvals (do not silently change approved contract): None.
- Next action, prerequisite or owner: Independent REV and QA gates on `feat/10-cycle-repair-dag` before T04 can be marked `VERIFIED` or integrated into `develop`.
- Documentation updated: `docs/repository-map.md`, `docs/handoffs/T04-cycle-repair-dag.md`, rustdoc on all new public items.

## Independent gate addendum (do not rewrite producer handoff)
- Role ID and distinct session label; actual model/effort if exposed: REV (independent subagent session `72f2b1bd-de8b-4aff-8bec-5e30a0647511`)
- Producer session / prior handoff path: `docs/handoffs/T04-cycle-repair-dag.md` (commits `17806f8`, `e853eab`; IMP session `67a5412c-f89b-4a68-8ab9-f8244d775dd0`)
- Reviewed base and exact head, or artifact SHA-256: base `dfee512`, head `e853eab` (`feat/10-cycle-repair-dag`)
- Scope / exact checks and evidence paths: Audited `crates/graph-algorithms/src/{lib.rs,topology.rs,dag.rs,resolution.rs}`, `crates/graph-algorithms/tests/repair_and_dag.rs`, `crates/graph-algorithms/Cargo.toml`, `docs/repository-map.md`, and `docs/handoffs/T04-cycle-repair-dag.md` against `D19–D22, D36`, `algorithms.md`, and `architecture-and-contracts.md`. Verified `#![forbid(unsafe_code)]`, std-only + `graph-core`, private fields/no `&mut Graph` exposure on `Dag`/`CycleResolution`, Kahn FIFO topological sort, ascending `0..n` DFS back-edge repair, semantic loss docs, and 6 integration tests (`graph1` 5 removed edges, `graph2` 21 removed edges).
- Verdict: PASS
- Findings, severity and reproducer: None blocking.
- Next role / task; prior evidence invalidated or retained with reason: Independent QA on `e853eab`; prior evidence retained.

### QA Gate
- Role ID and distinct session label; actual model/effort if exposed: QA (independent subagent session `c285978b-2556-463f-9a59-217579f78e58`)
- Producer session / prior handoff path: `docs/handoffs/T04-cycle-repair-dag.md` (`e853eab`; REV PASS at `e853eab`)
- Reviewed base and exact head, or artifact SHA-256: base `dfee512`, head `e853eab` (`feat/10-cycle-repair-dag`)
- Scope / exact checks and evidence paths:
  - `git status --short --branch` -> exit 0 (clean tree on `feat/10-cycle-repair-dag`)
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> exit 0
  - `cargo test --workspace --all-targets --locked` -> exit 0 (42 passed: `cycle_analysis` 8, `repair_and_dag` 6, `cli_smoke` 1, `input_parser` 17, `graph-core` unit 2, `graph_core` 8; 0 failed, 0 ignored)
  - `cargo build --workspace --release --locked` -> exit 0
  - `git diff --stat dfee512..e853eab` -> no `Cargo.toml`/`Cargo.lock` changes; zero `unsafe` usage in `crates/graph-algorithms/src/`.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: ORCH to mark T04 `VERIFIED` and integrate `feat/10-cycle-repair-dag` into `develop` via PR (#10). Prior REV evidence retained.

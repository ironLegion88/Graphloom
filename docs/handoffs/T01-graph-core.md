# Handoff: T01 — Graph core

- Task/issue/PR: T01 / GitHub issue #4 / PR pending
- State: implemented
- Branch, HEAD, base revision, dirty state: `feat/4-graph-core`, code commit `c68d130` (plus this handoff commit), base `27c9401`, clean after commit
- Scope and approved decisions: M01 / T01 (`D02–D13`, `D31–D35`, `D39`). Std-only `graph-core` with `#![forbid(unsafe_code)]`; no algorithm code, no `Cargo.toml` dependency changes, no edits to `docs/START-HERE.md` or `docs/master-plan.md`.
- Actual changes and paths/symbols:
  - `crates/graph-core/src/lib.rs`: `#![forbid(unsafe_code)]`, crate root re-exports (`Digraph`, `Edge`, `Graph`, `GraphError`, `NodeId`).
  - `crates/graph-core/src/error.rs`: `GraphError` (`InvalidEndpoint`, `DuplicateEdge`, `EdgeCountOverflow`, `AllocationFailed`) implementing `Debug`, `Clone`, `PartialEq`, `Eq`, `Display`, `Error`.
  - `crates/graph-core/src/graph.rs`: `NodeId`, `Edge` (`Copy`, `Eq`, `Hash`, `Ord`), `Digraph` trait, `Graph` (`new`, `try_new`, `from_edges`, `node_count`, `edge_count`, `neighbors`, `has_edge`, `add_edge`, `remove_edge`, `impl Digraph for Graph`), and 2 internal unit tests (`monotonic_and_duplicate_helpers`, `try_new_rejects_excessive_allocation`).
  - `crates/graph-core/tests/graph_core.rs`: 8 integration tests covering 0-node graphs, isolates/reverse edges/self-loops, bulk duplicate rejection vs `add_edge` no-op, sorted neighbors after unsorted input/mutations, invalid endpoint errors with no mutation, `Clone` independence, `Digraph` trait bounds, and `Edge`/`GraphError` traits.
  - `docs/repository-map.md`: updated `Core` row with actual paths, symbols, and test path.
- Exact verification commands, results/exit status and evidence paths:
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0
  - `cargo test --workspace --all-targets --locked`: exit 0 (`graph-core` unit: 2 passed; `graph-core` integration: 8 passed; `graph-cli` smoke: 1 passed; `graph-algorithms`: 0 tests)
  - `cargo build --workspace --release --locked`: exit 0
- Known limitations / failed approaches / unresolved blockers: None.
- Deviations or pending approvals (do not silently change approved contract): Added `Edge::new` and `Graph::try_new` as small idiomatic constructors within the approved `graph-core` contract; no contract or dependency changes.
- Next action, prerequisite or owner: Independent `REV` and `QA` gates on `feat/4-graph-core` before PR/integration into `develop`.
- Documentation updated: `docs/repository-map.md`, `docs/handoffs/T01-graph-core.md`.

## Independent gate addendum (do not rewrite producer handoff)
- Role ID and distinct session label; actual model/effort if exposed:
- Producer session / prior handoff path:
- Reviewed base and exact head, or artifact SHA-256:
- Scope / exact checks and evidence paths:
- Verdict: PASS | CHANGES_REQUIRED | BLOCKED | NOT_RUN (explicit exception is not PASS)
- Findings, severity and reproducer:
- Next role / task; prior evidence invalidated or retained with reason:

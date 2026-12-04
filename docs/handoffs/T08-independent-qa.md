# Handoff — T08 Independent QA

- Task/issue/PR: M07 / T08 (Independent QA and review), GitHub issue `#18`
- State: implemented (QA evidence produced, awaiting `REV` audit)
- Branch, HEAD, base revision, dirty state: `chore/18-independent-qa`, base/candidate `f3fd2d4` (`Merge pull request #17 from ironLegion88/feat/16-cli-integration`), clean working tree prior to writing this handoff (`.venv` is gitignored)
- Scope and approved decisions: T08 independent QA on exact candidate revision `f3fd2d4` without modifying Rust production/test code or `verification/reference/`. Verifies D01–D50 and R01–R20 traceability, workspace gates, isolated Python/NetworkX oracle regeneration, release CLI output comparison, and code/test coverage audit.
- Actual changes and paths/symbols:
  - Added `docs/handoffs/T08-independent-qa.md` (no production, test, or reference files modified).

## Exact verification commands, results/exit status and evidence paths

### 1. Git baseline
- `git status --short --branch` -> exit `0`, branch `## chore/18-independent-qa`, clean.
- `git log -n 3 --oneline` -> exit `0`:
  - `f3fd2d4 Merge pull request #17 from ironLegion88/feat/16-cli-integration`
  - `8c339a0 docs(handoff): record T07 REV/QA pass and VERIFIED status`
  - `7960334 docs(handoffs): add T07 CLI integration producer handoff`

### 2. Full workspace gates on `f3fd2d4`
- `cargo fmt --all -- --check` -> exit `0` (clean, no formatting diffs).
- `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> exit `0` (0 warnings).
- `cargo test --workspace --all-targets --locked` -> exit `0`, **67 passed, 0 failed, 0 ignored**:
  - `graph-algorithms`: `src/lib.rs` (0), `tests/cycle_analysis.rs` (8), `tests/reachability_and_scheduling.rs` (8), `tests/repair_and_dag.rs` (6).
  - `graph-cli`: `src/lib.rs` (0), `src/main.rs` (0), `tests/cli_integration.rs` (6), `tests/cli_smoke.rs` (5), `tests/graph_generation.rs` (7), `tests/input_parser.rs` (17), `examples/generate_graphs.rs` (0).
  - `graph-core`: `src/lib.rs` (2), `tests/graph_core.rs` (8).
- `cargo build --workspace --release --locked` -> exit `0`.
- `cargo tree -p graph-cli --edges normal` -> exit `0`:
  - `graph-cli v0.1.0` depends only on `graph-algorithms v0.1.0` and `graph-core v0.1.0` (zero RNG or external graph crates in production `graph-cli`).

### 3. Independent oracle regeneration (`.venv`, `Python 3.13.2`, `networkx==3.6.1`)
- `python -m venv .venv` -> exit `0`.
- `.\.venv\Scripts\python.exe -m pip install -r verification/requirements.txt` -> exit `0` (`networkx-3.6.1` installed).
- `.\.venv\Scripts\python.exe verification/oracle.py --out $env:TEMP\graph-oracle-check graph1_simple_50.txt graph2_complex_300.txt` -> exit `0` (`graph1_simple_50.txt`: 5 cycles, 5 removals; `graph2_complex_300.txt`: 26 cycles, 21 removals).
- SHA-256 comparison against `verification/reference/`:
  - `graph1_simple_50.json`: `FEF13E1A5EC05E9D7E854C6B2264984DF29AFF65179ADC9CB29B6A220B6133C6` (exact byte match = `True`).
  - `graph2_complex_300.json`: `5FBBAAEDA186509C66D800E9880B925101581348991FF7EFB623D36CAED0A294` (exact byte match = `True`).
- Temporary `$env:TEMP\graph-oracle-check` directory removed after comparison.

### 4. Release CLI execution and oracle comparison
- Note for Windows PowerShell 5.1: `>` redirection in PowerShell 5.1 encodes stdout as UTF-16LE with BOM, which causes UTF-8 decode failure in `compare_output.py`. Running via `cmd /c "... > ..."` preserves raw UTF-8 stdout bytes.
- `cmd /c "cargo run --release --locked -- graph1_simple_50.txt > ...qa_graph1.txt"` -> exit `0`.
- `cmd /c "cargo run --release --locked -- graph2_complex_300.txt > ...qa_graph2.txt"` -> exit `0`.
- `.\.venv\Scripts\python.exe verification/compare_output.py verification/reference/graph1_simple_50.json ...qa_graph1.txt` -> exit `0` (`PASS: ... matches all expected cycles, removals, counts and per-source batches`).
- `.\.venv\Scripts\python.exe verification/compare_output.py verification/reference/graph2_complex_300.json ...qa_graph2.txt` -> exit `0` (`PASS: ... matches all expected cycles, removals, counts and per-source batches`).
- Temporary stdout files removed after comparison.

### 5. Coverage, safety, and D01–D50 / R01–R20 traceability audit
- **Unsafe & panic/unwrap audit**:
  - `#![forbid(unsafe_code)]` verified present in `crates/graph-core/src/lib.rs`, `crates/graph-algorithms/src/lib.rs`, and `crates/graph-cli/src/lib.rs`.
  - Recursive scan of all `crates/*/src/**/*.rs` for `.unwrap(`, `.expect(`, `panic!(`, `todo!(`, `unimplemented!(` returned 0 matches.
- **Test coverage audit**:
  - `crates/graph-algorithms/tests/cycle_analysis.rs`: `exhaustive_tiny_graphs_match_independent_oracle` tests all $2^0 + 2^1 + 2^4 + 2^9 = 531$ labeled digraphs for $n \in \{0, 1, 2, 3\}$ (including self-loops) against independent `brute_force_sccs` and `brute_force_cycles`.
  - `crates/graph-algorithms/tests/reachability_and_scheduling.rs`: `seeded_random_dags_match_bfs_and_kahn_oracles` tests 25 seeded random DAGs across all sources against independent `bfs_reachable_from` and `kahn_affected_frontier_schedule` + `assert_schedule_invariants`.
  - `crates/graph-cli/tests/input_parser.rs` (17 tests): covers CRLF, whitespace, trailing blank lines, missing final newline, empty/blank header, interior blank lines, negative/plus/non-integer tokens, `usize` overflow, wrong token counts, too few/extra edges, invalid endpoints, duplicate edges with physical line, `0 0` graph, isolated node graph, `io::Error` source retention, and both supplied fixtures.
  - `crates/graph-core/tests/graph_core.rs` (8 tests) + `crates/graph-core/src/graph.rs` (2 unit tests): covers counts with isolates, reverse edges, self-loops, bulk duplicate rejection vs `add_edge` no-op, sorted neighbors after unsorted input/mutation, invalid endpoints with no mutation on error, empty 0-node graph, clone independence, `Digraph` trait usage/bounds, `Edge`/`GraphError` traits, and excessive allocation rejection.
- **D01–D50 & R01–R20 traceability**:
  - D01-C (3-crate workspace with `default-members = ["crates/graph-cli"]`), D02–D13 (vector adjacency, `usize` `NodeId`, `Copy` `Edge`, temporary transpose, sorted unique neighbors, private fields, `&impl Digraph`), D14–D22 (3-color DFS, Kosaraju SCC, SCC-restricted canonical DFS, ascending DFS back-edge removal, separate `Graph` reconstruction, repair diagnostics), D23–D30 (outgoing direction, source excluded, iterative DFS reachability, cached topo + longest-path batching, streaming per-source output, single-threaded), D31–D42 (buffered strict line-by-line parser, duplicate rejection, custom error enums, single positional CLI arg, deterministic plain text), D43–D50 (programmatic structured/seeded random fixtures with `rand`/`rand_chacha` confined to `graph-cli` `[dev-dependencies]`, independent verification, no silent cycle caps) all align with implemented code and tests.
  - R01–R16 are verified on `f3fd2d4`; R17–R20 are scoped to T09–T11.
- **Complexity, memory ownership, and determinism**:
  - `Graph` owns `Vec<Vec<NodeId>>` with no `Rc`/`RefCell`/pointer cycles; `Dag` owns validated `Graph` + cached topological order; `write_analysis` streams per-source schedules via `BufWriter` without materializing an all-source schedule matrix.
  - Determinism verified via sorted adjacency normalization, ascending root/neighbor traversals, repeat CLI output identity (`cli_integration.rs`), and edge-permutation invariance (`cli_edge_permutation_invariance_on_graph1`).

- Known limitations / failed approaches / unresolved blockers:
  - PowerShell 5.1 `>` redirection writes UTF-16LE with BOM; T09 official output capture on Windows must use `cmd /c`, `Start-Process`, or raw binary stream redirection to preserve UTF-8 stdout bytes.
  - No functional blockers found.
- Deviations or pending approvals: None.
- Next action, prerequisite or owner: `REV` independent audit of this T08 QA evidence, followed by `ORCH` status verification and transition to T09.
- Documentation updated: `docs/handoffs/T08-independent-qa.md`.

## Independent gate addendum
- Role ID and distinct session label; actual model/effort if exposed: `QA` (subagent session `73bb2448-ee6b-4d4f-9c2d-acb50335e339`)
- Producer session / prior handoff path: `docs/handoffs/T07-cli-integration.md` (base/candidate `f3fd2d4`)
- Reviewed base and exact head, or artifact SHA-256: `f3fd2d4`
- Scope / exact checks and evidence paths: Full workspace gates (`fmt`, `clippy`, `test`, `build --release`, `tree`), isolated `.venv` oracle regeneration and SHA-256 comparison, release CLI output comparison via `verification/compare_output.py`, and code/test/traceability audit as recorded above.
- Verdict: PASS
- Findings, severity and reproducer: None (note only: PowerShell 5.1 `>` UTF-16LE encoding behavior documented for T09 capture).
- Next role / task; prior evidence invalidated or retained with reason: `REV` to audit T08 QA evidence; `ORCH` to verify T08 and proceed to T09. Prior T00–T07 evidence retained (`f3fd2d4` unchanged).


### REV Gate
- Role ID and distinct session label; actual model/effort if exposed: REV (independent subagent session `97e03c4b-e138-4b43-97a5-85f8e5127c97`)
- Producer session / prior handoff path: `docs/handoffs/T08-independent-qa.md` (`2e4a6af`; QA session `73bb2448-ee6b-4d4f-9c2d-acb50335e339`)
- Reviewed base and exact head, or artifact SHA-256: base `f3fd2d4`, head `2e4a6af` (`chore/18-independent-qa`)
- Scope / exact checks and evidence paths: Audited `docs/handoffs/T08-independent-qa.md` against `docs/master-plan.md` (T08), `docs/design-decisions.md` (D01–D50), `docs/specification.md` (R01–R16), `verification/requirements.txt`, `verification/compare_output.py`, and spot-checked crates/tests (`#![forbid(unsafe_code)]`, zero RNG in `graph-cli` `[dependencies]`, `Dag` immutability, oracle SHA-256 claims).
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: ORCH to mark T08 `VERIFIED`, integrate `chore/18-independent-qa` into `develop` via PR (#18), and proceed to T09. Prior QA evidence retained.
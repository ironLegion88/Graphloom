# Handoff — T07 CLI integration and output

- Task/issue/PR: T07 / GitHub issue `#16` / PR pending
- State: implemented
- Branch, HEAD, base revision, dirty state: `feat/16-cli-integration`, `2ea299c` (plus this handoff commit), base `3f0442a`, clean
- Scope and approved decisions: D22, D29, D37–D42; `docs/specification.md` output contract and CLI requirements; `docs/architecture-and-contracts.md` `graph-cli` contract.
- Actual changes and paths/symbols:
  - `crates/graph-cli/src/output.rs`: `CliError` (`Debug`, `Display`, `Error`, `From<LoadError|AnalysisError|io::Error>`), `write_schedule`, `write_analysis` (single `resolve_cycles` / `Dag` reuse, per-source reachability comparison with fresh workspace, deterministic plain-text labels, streaming per-source schedules `0..node_count`, explicit `flush()`).
  - `crates/graph-cli/src/lib.rs`: exposed `pub mod output;` and re-exported `CliError`, `write_analysis`, `write_schedule`.
  - `crates/graph-cli/src/main.rs`: `args_os` single-file arity check, `load_graph`, `BufWriter` over `io::stdout().lock()`, `ExitCode::FAILURE` and stderr diagnostics with empty stdout on load/arity errors.
  - `crates/graph-cli/tests/cli_smoke.rs`: replaced bootstrap placeholder test with valid invocation, 0-arg, 2-arg, missing-file, and malformed-file CLI tests.
  - `crates/graph-cli/tests/cli_integration.rs`: binary tests comparing full `graph1_simple_50.txt` and `graph2_complex_300.txt` stdout against `verification/reference/*.json`, byte-identical repeatability, edge-permutation invariance, zero-node graph, isolates/all-sources output, and `CliError`/`write_analysis` checks.
  - `docs/repository-map.md`: updated CLI row with `output.rs` and `cli_integration.rs`.
- Exact verification commands, results/exit status and evidence paths:
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0
  - `cargo test --workspace --all-targets --locked`: exit 0 (`graph-core` 2+8, `graph-algorithms` 8+8+6, `graph-cli` 6+5+7+17 = 67 tests passed, 0 failed)
  - `cargo build --workspace --release --locked`: exit 0
  - `cargo run --release --locked -- graph1_simple_50.txt` + `python verification/compare_output.py verification/reference/graph1_simple_50.json <tmp>`: exit 0 (`PASS`)
  - `cargo run --release --locked -- graph2_complex_300.txt` + `python verification/compare_output.py verification/reference/graph2_complex_300.json <tmp>`: exit 0 (`PASS`)
- Known limitations / failed approaches / unresolved blockers: none.
- Deviations or pending approvals (do not silently change approved contract): none.
- Next action, prerequisite or owner: independent REV and QA review of `feat/16-cli-integration` against `3f0442a`.
- Documentation updated: `docs/repository-map.md`, `docs/handoffs/T07-cli-integration.md`.

## Independent gate addendum (do not rewrite producer handoff)
- Role ID and distinct session label; actual model/effort if exposed: REV (independent subagent session `49d08d1d-7715-4d2e-a868-699f41e3532f`)
- Producer session / prior handoff path: `docs/handoffs/T07-cli-integration.md` (commits `2ea299c`, `7960334`; IMP session `ee9df206-3145-40e1-8235-72919455007f`)
- Reviewed base and exact head, or artifact SHA-256: base `3f0442a`, head `7960334` (`feat/16-cli-integration`)
- Scope / exact checks and evidence paths: Inspected `crates/graph-cli/Cargo.toml`, `crates/graph-cli/src/{lib.rs,main.rs,output.rs}`, `crates/graph-cli/tests/{cli_smoke.rs,cli_integration.rs}`, `docs/repository-map.md`, and `docs/handoffs/T07-cli-integration.md` against `D22, D29, D37–D42`, `specification.md`, `architecture-and-contracts.md`, and `verification/compare_output.py`. Verified `CliError`, `write_schedule`, `write_analysis`, `main.rs` arity/stdout/stderr handling, `#![forbid(unsafe_code)]`, zero new deps, single `resolve_cycles`/`Dag` reuse, all-sources streaming, and CLI tests.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: Independent QA on `7960334`; prior evidence retained.

### QA Gate
- Role ID and distinct session label; actual model/effort if exposed: QA (independent subagent session `ac9da7ef-f34a-4270-aba0-782e76fc170d`)
- Producer session / prior handoff path: `docs/handoffs/T07-cli-integration.md` (`7960334`; REV PASS at `7960334`)
- Reviewed base and exact head, or artifact SHA-256: base `3f0442a`, head `7960334` (`feat/16-cli-integration`)
- Scope / exact checks and evidence paths:
  - `git status --short --branch` -> exit 0 (clean tree on `feat/16-cli-integration`)
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> exit 0
  - `cargo test --workspace --all-targets --locked` -> exit 0 (68 passed: `cycle_analysis` 8, `reachability_and_scheduling` 8, `repair_and_dag` 6, `cli_integration` 6, `cli_smoke` 5, `graph_generation` 7, `input_parser` 17, `graph-core` unit 2, `graph_core` 8; 0 failed, 0 ignored)
  - `cargo build --workspace --release --locked` -> exit 0
  - `cargo run --release --locked -- graph1_simple_50.txt` + `python verification/compare_output.py verification/reference/graph1_simple_50.json <tmp>` -> exit 0 (`PASS`)
  - `cargo run --release --locked -- graph2_complex_300.txt` + `python verification/compare_output.py verification/reference/graph2_complex_300.json <tmp>` -> exit 0 (`PASS`)
  - `git diff --stat 3f0442a..7960334` -> no `Cargo.toml`/`Cargo.lock` changes.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: ORCH to mark T07 `VERIFIED` and integrate `feat/16-cli-integration` into `develop` via PR (#16). Prior REV evidence retained.

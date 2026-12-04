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
- Role ID and distinct session label; actual model/effort if exposed:
- Producer session / prior handoff path:
- Reviewed base and exact head, or artifact SHA-256:
- Scope / exact checks and evidence paths:
- Verdict: PASS | CHANGES_REQUIRED | BLOCKED | NOT_RUN (explicit exception is not PASS)
- Findings, severity and reproducer:
- Next role / task; prior evidence invalidated or retained with reason:

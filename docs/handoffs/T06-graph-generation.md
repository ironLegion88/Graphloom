# Handoff — T06 Graph generation

- Task/issue/PR: `T06` / GitHub issue `#14` / PR pending
- State: implemented
- Branch, HEAD, base revision, dirty state: `feat/14-graph-generation`, code HEAD `99105a8` (handoff commit follows), base `de32aa9`, clean working tree before handoff commit
- Scope and approved decisions: D43–D46 (programmatic structured families, seeded `G(n,m)` and random DAG without unbounded rejection, targeted cycle fixtures, `ChaCha20Rng` via `rand = "0.10.4"` and `rand_chacha = "0.10.0"` confined to `graph-cli` `[dev-dependencies]`, zero RNG in production `graph-cli` binary)
- Actual changes and paths/symbols:
  - `crates/graph-cli/Cargo.toml`, `Cargo.lock`: added `rand = "0.10.4"` and `rand_chacha = "0.10.0"` under `[dev-dependencies]`
  - `crates/graph-cli/examples/generator/mod.rs`: `SelfLoopPolicy`, `GenerationError`, `max_directed_edges`, `max_dag_edges`, `random_directed_graph`, `random_dag`, `structured_mixed_graph`, `chain_dag`, `star_dag`, `layered_dag`, `disjoint_rings`, `targeted_overlapping_cycles`, `write_graph_text`, `save_graph_file`
  - `crates/graph-cli/examples/generate_graphs.rs`: CLI example supporting curated suite (`--out-dir data/generated`) and parameterized single-graph generation (`--kind ... --out ...`)
  - `data/generated/`: `structured_mixed_56.txt` (N=56, M=60), `random_digraph_50_50_seed42.txt` (N=50, M=50, allow self-loops, seed 42), `random_dag_50_65_seed43.txt` (N=50, M=65, seed 43), `random_dag_300_492_seed44.txt` (N=300, M=492, seed 44), `targeted_overlapping_cycles.txt` (N=10, M=13)
  - `crates/graph-cli/tests/graph_generation.rs`: 7 integration tests covering structured properties, family helpers, seeded reproducibility, self-loop policy, 100% dense saturation without unbounded rejection, DAG acyclicity, impossible edge counts, and saved fixture round-trips
  - `docs/repository-map.md`, `docs/reproducibility.md`: updated with T06 symbols, commands, RNG versions, seeds, and generated fixtures
- Exact verification commands, results/exit status and evidence paths:
  - `cargo tree -p graph-cli --edges normal` -> exit 0 (production `graph-cli` depends only on `graph-algorithms` and `graph-core`)
  - `cargo run -p graph-cli --example generate_graphs -- --out-dir data/generated` -> exit 0 (generated 5 fixtures)
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> exit 0
  - `cargo test --workspace --all-targets --locked` -> exit 0 (all tests passed: `graph-core` 2+8, `graph-algorithms` 8+8+6, `graph-cli` 1+7+17)
  - `cargo build --workspace --release --locked` -> exit 0
- Known limitations / failed approaches / unresolved blockers: none
- Deviations or pending approvals (do not silently change approved contract): none
- Next action, prerequisite or owner: Independent REV and QA gates on `feat/14-graph-generation` before integration
- Documentation updated: `docs/repository-map.md`, `docs/reproducibility.md`, `docs/handoffs/T06-graph-generation.md`


## Independent gate addendum (do not rewrite producer handoff)
- Role ID and distinct session label; actual model/effort if exposed: REV (independent subagent session `c038d210-72d5-4869-ae15-f143a400a532`)
- Producer session / prior handoff path: `docs/handoffs/T06-graph-generation.md` (`4d62143`..`7df7c96`; IMP session `fd432338-9215-4f52-ae43-0f3ac68cb35e`)
- Reviewed base and exact head, or artifact SHA-256: base `de32aa9`, head `7df7c96` (`feat/14-graph-generation`)
- Scope / exact checks and evidence paths: Inspected `crates/graph-cli/Cargo.toml`, `crates/graph-cli/src/lib.rs`, `crates/graph-cli/examples/generator/mod.rs`, `crates/graph-cli/examples/generate_graphs.rs`, `crates/graph-cli/tests/graph_generation.rs`, all 5 fixtures in `data/generated/`, `docs/repository-map.md`, `docs/reproducibility.md`, and `docs/handoffs/T06-graph-generation.md` against `D43–D46`, `testing-and-evaluation.md`, and `architecture-and-contracts.md`. Verified RNG crates confined to `[dev-dependencies]`, overflow-checked bounds and Floyd's O(m) sampling without replacement, deterministic `ChaCha20Rng`, `>=50/40` structured and random fixtures, and 7 integration tests.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: Independent QA on `7df7c96`; prior evidence retained.

### QA Gate
- Role ID and distinct session label; actual model/effort if exposed: QA (independent subagent session `0af029b9-9609-49ad-9151-58315f608697`)
- Producer session / prior handoff path: `docs/handoffs/T06-graph-generation.md` (`7df7c96`; REV PASS at `7df7c96`)
- Reviewed base and exact head, or artifact SHA-256: base `de32aa9`, head `7df7c96` (`feat/14-graph-generation`)
- Scope / exact checks and evidence paths:
  - `git status --short --branch` -> exit 0 (clean tree on `feat/14-graph-generation`)
  - `cargo tree -p graph-cli --edges normal` -> exit 0 (zero RNG crates in production `graph-cli`)
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> exit 0
  - `cargo test --workspace --all-targets --locked` -> exit 0 (57 passed: `cycle_analysis` 8, `reachability_and_scheduling` 8, `repair_and_dag` 6, `cli_smoke` 1, `graph_generation` 7, `input_parser` 17, `graph-core` unit 2, `graph_core` 8; 0 failed, 0 ignored)
  - `cargo build --workspace --release --locked` -> exit 0
  - Verified `data/generated/` fixtures (`>=50/40` structured, random digraph, random DAG) and `MANIFEST.sha256` root fixtures untouched.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: ORCH to mark T06 `VERIFIED` and integrate `feat/14-graph-generation` into `develop` via PR (#14). Prior REV evidence retained.
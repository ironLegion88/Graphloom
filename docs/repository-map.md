# Repository map — Graphloom

Status: T00–T10 implemented, verified, and integrated on `develop`; T11 release packaging pending. Update map to actual symbols and paths after each integrated task. Keep map concise, no source duplication.

| Area | Path / important symbols | Reads / depends on | Tests / authority |
|---|---|---|---|
| Workspace | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.gitignore`, `.gitattributes` | pinned `1.98.1`, edition `2024`, resolver `3`, default `graph-cli` | T00; `architecture-and-contracts.md` |
| Core | `crates/graph-core/src/{lib.rs,graph.rs,error.rs}` (`NodeId`, `Edge`, `Graph`, `Digraph`, `GraphError`) | std only | `crates/graph-core/tests/graph_core.rs` (T01; D02–13,31–35,39) |
| Algorithms | `crates/graph-algorithms/src/{lib.rs,error.rs,scc.rs,cycles.rs,topology.rs,dag.rs,resolution.rs,reachability.rs,scheduling.rs}` (`AnalysisError`, `Cycle`, `Dag`, `CycleResolution`, `RefreshSchedule`, `has_cycle`, `strongly_connected_components`, `enumerate_cycles`, `topological_order`, `resolve_cycles`, `reachable_from`, `refresh_schedule`) | `graph-core`, std only | `crates/graph-algorithms/tests/{cycle_analysis.rs,repair_and_dag.rs,reachability_and_scheduling.rs}` (T03–T05; A1–A7) |
| CLI | `crates/graph-cli/Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/input.rs` (`parse_graph`, `load_graph`, `ParseError`, `LoadError`), `src/output.rs` (`CliError`, `write_analysis`, `write_schedule`), `examples/generate_graphs.rs`, `examples/generator/mod.rs` (`SelfLoopPolicy`, `GenerationError`, `random_directed_graph`, `random_dag`, `structured_mixed_graph`, `targeted_overlapping_cycles`, `chain_dag`, `star_dag`, `layered_dag`, `disjoint_rings`, `write_graph_text`, `save_graph_file`), `examples/benchmark.rs`, `tests/{cli_smoke.rs,cli_integration.rs,input_parser.rs,graph_generation.rs}` | `graph-core`, `graph-algorithms`; `[dev-dependencies]` `rand = "0.10.4"`, `rand_chacha = "0.10.0"` | `input_parser.rs` (T02), `graph_generation.rs` (T06), `cli_smoke.rs`, `cli_integration.rs` (T07) |
| Fixtures | `graph1_simple_50.txt`, `graph2_complex_300.txt` (root, `-text` in `.gitattributes`), `data/generated/{structured_mixed_56.txt,random_digraph_50_50_seed42.txt,random_dag_50_65_seed43.txt,random_dag_300_492_seed44.txt,targeted_overlapping_cycles.txt}` | original byte-for-byte inputs + generated fixtures | SHA in `MANIFEST.sha256` / `verification/reference`; `graph_generation.rs` |
| Oracle | `verification/oracle.py`, `verification/compare_output.py`, `verification/reference/*.json` | Python NetworkX (dev only) | full reference cycle/repair/schedules |
| Evaluation | `runs/<id>/`, `output_graph1.txt`, `output_graph2.txt` (gitignored until T09) | final verified Rust revision | `reproducibility.md` |
| Report | `report/main.tex`, `report/Graphloom-Report.pdf`, `docs/report-guide.md` | design + implementation + T09 evidence (`236d918`) | claim audit, `RREV` review (T10) |
| CI & templates | `.github/workflows/ci.yml`, `.github/PULL_REQUEST_TEMPLATE.md`, `.github/ISSUE_TEMPLATE/task.yml` | pinned `1.98.1` | workspace fmt/clippy/test/build |
| Handoffs | `docs/handoffs/T00-bootstrap.md` – `docs/handoffs/T10-report.md` | `docs/handoff-template.md` | `docs/agent-workflow.md` |

Abbreviated `.../src` paths refer to `crates/graph-algorithms/src`. All crates use Rust library module names with underscores in imports. No workspace-level integration-test directory unless a real package hosts tests; put tests in owning crate (`crates/<crate>/tests/`), use `CARGO_MANIFEST_DIR`-relative fixture paths or helper. For CLI tests use Cargo's binary environment variable or documented root run. Use `rg` targeted by symbol/module, not broad whole-repo reading. Keep links and commands aligned with actual code. If a crate splits or symbols change, update this map and request approval for public contract changes.

## Document navigation
`identity.md` owns naming; `agent-workflow.md` owns mandatory role gates, delegation and session fallback. `prompts/` has distinct role prompts. See handoff template for revision-bound records.

`AGENTS.md` instructions → `START-HERE.md` current snapshot → `master-plan.md` task → `specification.md` behavior → `architecture-and-contracts.md` interfaces → `algorithms.md` implementation/proofs → `design-decisions.md` rationale by ID → `testing-and-evaluation.md` checks → `reproducibility.md` commands/evidence → `report-guide.md` draft → `roadmap.md` deferred work. PDFs under references are original assignment authority. `prompts/` are reusable task entry points, not replacement policies.

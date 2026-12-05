# Graphloom

A Rust workspace for directed graph dependency analysis, cycle resolution, reachability, and logical parallel refresh scheduling (CS-2102 Assignment 6).

## Overview
Graphloom parses directed edge-list graphs (including self-loops, disconnected components, and isolated vertices) and produces:
- **Cycle detection & complete enumeration**: three-color DFS existence check, Kosaraju SCC decomposition, and SCC-restricted canonical DFS enumerating all simple cycles in lexicographic order.
- **Deterministic cycle repair & DAG validation**: ascending DFS back-edge removal reconstructing a separate repaired graph validated via Kahn's topological sort (`Dag`), with reachability-loss diagnostics.
- **Reachability & parallel refresh scheduling**: iterative DFS `reachable_from` and longest-path topological `refresh_schedule` for every node `0..N-1` on the resolved DAG.

## Workspace Layout
- `crates/graph-core` — `std`-only core types (`NodeId`, `Edge`, `Graph`, `Digraph`, `GraphError`) with `#![forbid(unsafe_code)]`.
- `crates/graph-algorithms` — `std`-only + `graph-core` analysis modules (`cycles`, `scc`, `resolution`, `topology`, `dag`, `reachability`, `scheduling`, `error`) with `#![forbid(unsafe_code)]`.
- `crates/graph-cli` — default binary `graph-cli` (buffered parser, formatted plain-text evaluator, zero RNG in production) plus `generate_graphs` and `benchmark` examples (`rand 0.10.4` / `rand_chacha 0.10.0` confined to `[dev-dependencies]`).
- `data/generated/` — deterministic and seeded random graph fixtures (`>=50` nodes, `>=40` edges, plus random DAGs and targeted cycle structures).
- `verification/` — independent Python/NetworkX oracle (`oracle.py`, `compare_output.py`, and reference JSONs in `verification/reference/`).
- `report/` — LaTeX source (`report/main.tex`) and compiled technical report (`report/Graphloom-Report.pdf`).
- `docs/` — specifications, design register (`D01–D50`), architecture contracts, algorithm proofs, reproducibility runbook, and per-task handoffs (`docs/handoffs/`).

## Quickstart
Pinned toolchain: Rust `1.98.1` (`rust-toolchain.toml`, edition `2024`, resolver `3`).

```sh
# Evaluate the two provided graphs from the repository root
cargo run --release --locked -- graph1_simple_50.txt
cargo run --release --locked -- graph2_complex_300.txt

# Workspace quality and test gates (67 tests)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --release --locked
```

## Generators, Benchmarks, and Report
```sh
# Regenerate curated fixtures under data/generated/
cargo run -p graph-cli --example generate_graphs -- --out-dir data/generated

# Run D49 phase-by-phase release benchmarks
cargo run --release --locked -p graph-cli --example benchmark

# Recompile the technical report from the repository root (MiKTeX / pdfTeX)
pdflatex -interaction=nonstopmode -disable-installer -jobname=Graphloom-Report -output-directory=report report/main.tex
```

## Inputs and Private References
The two supplied graph files (`graph1_simple_50.txt`, `graph2_complex_300.txt`) are preserved byte-for-byte at the repository root (`MANIFEST.sha256`). Private coursework PDFs and `docs/references/global-CLAUDE.md` are gitignored under `docs/references/`. See [docs/START-HERE.md](docs/START-HERE.md), [docs/master-plan.md](docs/master-plan.md), and [docs/reproducibility.md](docs/reproducibility.md) for full details.

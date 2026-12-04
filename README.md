# Graphloom — assignment foundation (bootstrap)

A Rust workspace for directed graph analysis, with a future graph experimentation and educational playground. The initial release focuses on CS-2102 Assignment 6: directed cycles, cycle repair, reachability and dependency-safe parallel refresh schedules. Currently at M00 bootstrap scaffold; the CLI binary compiles and exits non-zero as an unimplemented placeholder until T07.

**Start with `AGENTS.md`, `docs/START-HERE.md`, and `docs/master-plan.md`.** All D01–D50 selections are recorded in `docs/design-decisions.md`; requirements and implementation contracts are under `docs/`.

## Toolchain
- Pinned Rust toolchain: `1.98.1` (`rust-toolchain.toml`, components `rustfmt`, `clippy`)
- Cargo workspace: `resolver = "3"`, `edition = "2024"`, `default-members = ["crates/graph-cli"]`
- Workspace crates: `graph-core`, `graph-algorithms`, `graph-cli` (no external dependencies in v1 core/algorithms/evaluator; `rand 0.10.4` / `rand_chacha 0.10.0` selected for T06 graph generation)

## Inputs and private references
The two supplied graph files (`graph1_simple_50.txt`, `graph2_complex_300.txt`) are preserved byte-for-byte at the workspace root. Private coursework PDFs and `docs/references/global-CLAUDE.md` are gitignored under `docs/references/`; keep them local only unless distribution is authorized. Before T10 report drafting, copy the local final `FleetMesh-Report(2).pdf` into `docs/references/`.

## Verified workspace commands (M00 scaffold)
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --release --locked
```

## Planned evaluator commands (after T07 implementation)
```sh
cargo run --release -- graph1_simple_50.txt
cargo run --release -- graph2_complex_300.txt
```
At M00, invoking `cargo run --release --locked -- graph1_simple_50.txt` resolves `graph-cli`, prints `graph-cli: evaluator not yet implemented (bootstrap scaffold only)` to stderr, and exits with status `1`. No official outputs or report exist yet.

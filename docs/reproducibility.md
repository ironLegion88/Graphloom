# Reproducibility and release runbook

Status: commands below planned until M00/T07 verify. Run from workspace root unless indicated. Preserve exact original file names/bytes. Do not distribute coursework or personal references publicly without approval. If private files omitted from remote, restore local copies before tests/report and validate hashes from independent reference.

## Environment and build
Record `rustc -Vv`, `cargo -V`, `rustup show active-toolchain`, OS/CPU. M00 pin exact verified stable and install missing components only as authorized; root `Cargo.lock` generated and tracked. CI uses same toolchain; record actual steps. Commands after bootstrap:
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-targets --locked
cargo build --workspace --release --locked
```
If all-features behavior differs, run required feature combinations and record. Workspace root default-members CLI only; explicit --workspace for full gates. No claiming CI passed unless actual CI status checked.

## Graph generation (T06)
Seeded random generation uses `ChaCha20Rng::seed_from_u64(seed)` from `rand_chacha = "0.10.0"` and `rand = "0.10.4"`, confined to `crates/graph-cli` `[dev-dependencies]` (the production `graph-cli` binary has no RNG dependencies). Regenerate the curated fixture suite under `data/generated/` from workspace root:
```sh
cargo run -p graph-cli --example generate_graphs -- --out-dir data/generated
```
Single-graph custom generation:
```sh
cargo run -p graph-cli --example generate_graphs -- --kind <random-digraph|random-dag|structured-mixed|targeted-cycles> [--nodes <N>] [--edges <M>] [--seed <S>] [--forbid-self-loops] --out <FILE>
```
Curated `data/generated/` fixtures:
- `data/generated/structured_mixed_56.txt`: `kind=structured-mixed`, `N=56`, `M=60`, deterministic (layered diamonds/shortcut, overlapping cycles, self-loop, 2-cycle, disconnected chain, 4 isolates).
- `data/generated/random_digraph_50_50_seed42.txt`: `kind=random-digraph`, `N=50`, `M=50`, `self_loops=allow`, `seed=42`.
- `data/generated/random_dag_50_65_seed43.txt`: `kind=random-dag`, `N=50`, `M=65`, `self_loops=forbid`, `seed=43`.
- `data/generated/random_dag_300_492_seed44.txt`: `kind=random-dag`, `N=300`, `M=492`, `self_loops=forbid`, `seed=44`.
- `data/generated/targeted_overlapping_cycles.txt`: `kind=targeted-cycles`, `N=10`, `M=13`, deterministic (overlapping 3-cycles, self-loops, 2-cycle, outgoing tail, isolate).

## Benchmarks (D49)
Run the release-mode phase-by-phase benchmark harness from the workspace root:
```sh
cargo run --release -p graph-cli --example benchmark
```
Optional flags: `--warmups <N>` (default `3`, min `3`), `--iterations <N>` (default `11`, min `11`), `--suite <all|fixtures|generated>` (default `all`), `--max-cyclic-scc <N>` (default `32`, skips `enumerate_cycles` and `write_analysis` with an explicit reason when the largest cyclic SCC exceeds `N` nodes). Timings use `std::time::Instant` and `std::hint::black_box`; `write_analysis` is measured into an in-memory `Vec<u8>` sink without disk or terminal I/O.

## Independent fixture oracle (development only)
From package root, with Python available, use isolated venv (no global installs without approval):
```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r verification/requirements.txt
python verification/oracle.py --out /tmp/graph-oracle-check graph1_simple_50.txt graph2_complex_300.txt
diff -r verification/reference /tmp/graph-oracle-check
```
Use fresh output directory; script fails rather than overwrite existing reference unless explicitly given overwrite flag (none in seed script). Python version may vary; oracle JSON records NetworkX version and deterministic inputs, not machine-dependent timestamps. To verify compiled Rust stdout, use `verification/compare_output.py` with matching reference file, actual output. No Python oracle needed to run evaluator. If NetworkX installation unavailable, retain reference data and document unrerun status; don't falsely label independently rerun. Oracle cannot generate official text output.

## Capture actual outputs at T09
At verified revision with clean source and locked dependencies, capture exact assignment commands. Example shell (check each status, no `tee` without pipefail):
```sh
mkdir -p runs/assignment-eval
cargo run --release -- graph1_simple_50.txt > output_graph1.txt 2> runs/assignment-eval/graph1.stderr.txt
cargo run --release -- graph2_complex_300.txt > output_graph2.txt 2> runs/assignment-eval/graph2.stderr.txt
python3 verification/compare_output.py verification/reference/graph1_simple_50.json output_graph1.txt
python3 verification/compare_output.py verification/reference/graph2_complex_300.json output_graph2.txt
cargo run --release -- graph1_simple_50.txt > runs/assignment-eval/graph1.repeat.txt
cargo run --release -- graph2_complex_300.txt > runs/assignment-eval/graph2.repeat.txt
cmp output_graph1.txt runs/assignment-eval/graph1.repeat.txt
cmp output_graph2.txt runs/assignment-eval/graph2.repeat.txt
sha256sum graph1_simple_50.txt graph2_complex_300.txt output_graph1.txt output_graph2.txt
```
Use unique run IDs in real runs; don't overwrite prior evidence. `set -e` or explicit status handling, log failures. Redirect stdout only for official outputs; not summaries, no trimming. Re-run clean on changes affecting results. Captures should include exactly all cycles and schedules; stderr compilation diagnostics kept separately. Benchmark timing separate from output.

## Run manifest template (fill actual, not placeholder claims)
```
run_id:
kind: correctness | benchmark | provided-output | generation
started_at_utc:
revision:
working_tree_dirty:
source_diff_or_reason:
commands:
exit_statuses:
toolchain_and_profile:
platform_cpu_os:
inputs_and_sha256:
seeds_and_generator_versions:
configuration_and_repetitions:
raw_artifacts_and_sha256:
checks_and_results:
limitations_or_failures:
```
Keep manifests under runs/<unique-id>/manifest.md, raw data next to manifest, summary links in evaluation docs. Do not edit raw logs to fit claims; corrections create new manifest/revision. Distinguish source commit (before generated output/docs commit) from release commit. Avoid recording credentials/env dumps. Source graph files and generated inputs stored locally or tracked only when permission permits; include needed files in submission archive. Private evidence may stay local with pointers and explicit restore steps. No fabricated Git commit hashes.

## Release checklist
- [ ] T00–T10 acceptance criteria satisfied and required test results recorded.
- [ ] Exact root commands work; outputs complete and repeat byte-identical, oracle match.
- [ ] Structured/random generated graphs satisfy >=50 nodes >=40 edges; evidence and reproduction commands.
- [ ] README exact build/run/testing instructions, cycle policy and limitations.
- [ ] Report PDF + editable source prepared, claim audit/visual review; human approval/AI assistance acknowledgment as required.
- [ ] Archive contains Cargo.toml workspace members, Cargo.lock, source/tests, README, inputs, generated files, report PDF, output_graph1.txt and output_graph2.txt. Include additional relevant evaluation evidence; no need private FleetMesh PDF, global prefs, internal handoffs in submission.
- [ ] Exclude target/, .git/, .venv/, secrets, unnecessary logs/assets; no absolute paths or symlinks to unavailable dependencies.
- [ ] Unpack into temporary directory; build/test and run required commands; compare fresh outputs; record archive hash and inventory.
- [ ] Record source revision; release PR/merge/tag only with approval. No upload/submission by agent without explicit authorization.

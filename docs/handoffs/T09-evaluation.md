# Handoff: T09 — Evaluation, benchmarks, and official outputs

- Task/issue/PR: T09 / issue `#20` / PR pending
- State: implemented (QA evidence produced, awaiting `REV` audit)
- Branch, HEAD, base revision, dirty state: `feat/20-evaluation-outputs`, candidate source HEAD `33f53e9` (base `734871b`), clean working tree at evaluation time
- Scope and approved decisions: Capture official release UTF-8 stdout outputs (`output_graph1.txt`, `output_graph2.txt`), verify byte-identical repeat runs and independent Python reference matches, run the D49 phase-by-phase release benchmark harness (`warmups=3`, `iterations=11`, `suite=all`, `max_cyclic_scc=32`), and record derived reachability-loss and schedule summaries in `runs/t09-eval/manifest.md` without modifying Rust source code or `verification/reference/`.
- Actual changes and paths/symbols:
  - Gitignored local artifacts under `runs/t09-eval/` (`manifest.md`, `benchmark.txt`, `benchmark.stderr.txt`, `graph1.stderr.txt`, `graph2.stderr.txt`, `graph1.repeat.txt`, `graph1.repeat.stderr.txt`, `graph2.repeat.txt`, `graph2.repeat.stderr.txt`) and root `output_graph1.txt`, `output_graph2.txt`.
  - Tracked handoff: `docs/handoffs/T09-evaluation.md`.
- Exact verification commands, results/exit status and evidence paths:
  - Toolchain & host: `rustc 1.98.1 (48a229cea 2026-09-01)`, `cargo 1.98.1 (797e8a9bc 2026-08-05)`, `1.98.1-x86_64-pc-windows-msvc`; Windows 11 Home Single Language `10.0.22631` 64-bit, 12th Gen Intel(R) Core(TM) i5-1235U (10C/12T).
  - `cargo fmt --all -- --check` -> exit `0`
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` -> exit `0`
  - `cargo test --workspace --all-targets --locked` -> exit `0` (67 tests passed: 2 unit + 65 integration, 0 failed, 0 ignored)
  - `cargo build --workspace --release --locked` -> exit `0`
  - `cmd /c "cargo run --release --locked -- graph1_simple_50.txt > output_graph1.txt 2> runs\t09-eval\graph1.stderr.txt"` -> exit `0`
  - `cmd /c "cargo run --release --locked -- graph2_complex_300.txt > output_graph2.txt 2> runs\t09-eval\graph2.stderr.txt"` -> exit `0`
  - `cmd /c "cargo run --release --locked -- graph1_simple_50.txt > runs\t09-eval\graph1.repeat.txt 2> runs\t09-eval\graph1.repeat.stderr.txt"` -> exit `0`
  - `cmd /c "cargo run --release --locked -- graph2_complex_300.txt > runs\t09-eval\graph2.repeat.txt 2> runs\t09-eval\graph2.repeat.stderr.txt"` -> exit `0`
  - `.\.venv\Scripts\python.exe verification/compare_output.py verification/reference/graph1_simple_50.json output_graph1.txt` -> exit `0` (`PASS`)
  - `.\.venv\Scripts\python.exe verification/compare_output.py verification/reference/graph2_complex_300.json output_graph2.txt` -> exit `0` (`PASS`)
  - `cmd /c "cargo run --release --locked -p graph-cli --example benchmark > runs\t09-eval\benchmark.txt 2> runs\t09-eval\benchmark.stderr.txt"` -> exit `0`
- SHA-256 digests:
  - `graph1_simple_50.txt`: `56BE454B50A10CEEDA78F14FACB4553517AE9A39D4BE33F74E48F8F246212169`
  - `graph2_complex_300.txt`: `B0599D2681D637D9770D77964B8AF842A5757805D76345FD0E6167B98AAE12E3`
  - `output_graph1.txt` & `runs/t09-eval/graph1.repeat.txt`: `13ACF297B98D6FDF83B83198461A13202DC4EEC9D831E2C2C35CFF3AFC2D2DCC` (byte-identical)
  - `output_graph2.txt` & `runs/t09-eval/graph2.repeat.txt`: `5EC717C543FE7C5543C0E50885630CEEBA143DC7EAA7A43BD800672E395B65D2` (byte-identical)
  - `runs/t09-eval/benchmark.txt`: `F39F3E3BC6590EBC250E77AED0B2035553B5CEF3A35EDF8DE2197C61FCD06BD0`
- Derived reachability loss & schedule summary (MEASURED / DERIVED):
  - `graph1_simple_50.txt` (V=50, E=65, C=5): `removed_edges=5`, `orig_pairs=721`, `repaired_pairs=648`, `changed_sources=14`, `max_batches=17`, `max_batch_width=4`
  - `graph2_complex_300.txt` (V=300, E=492, C=26): `removed_edges=21`, `orig_pairs=12174`, `repaired_pairs=11595`, `changed_sources=70`, `max_batches=40`, `max_batch_width=27`
  - `data/generated/structured_mixed_56.txt` (V=56, E=60, C=7): `removed_edges=7`, `orig_pairs=325`, `repaired_pairs=277`, `changed_sources=10`, `max_batches=15`, `max_batch_width=4`
  - `data/generated/random_digraph_50_50_seed42.txt` (V=50, E=50, C=3): `removed_edges=3`, `orig_pairs=288`, `repaired_pairs=251`, `changed_sources=12`, `max_batches=12`, `max_batch_width=5`
  - `gen_random_digraph_100_120_seed104` (V=100, E=120, C=7): `removed_edges=5`, `orig_pairs=1443`, `repaired_pairs=903`, `changed_sources=34`, `max_batches=16`, `max_batch_width=10`
- Benchmark summary (MEASURED, release `--locked`, 3 warmups, 11 iterations, `max_cyclic_scc=32`, 0 skipped phases; `write_analysis` uses in-memory `Vec<u8>` sink):
  - `graph1_simple_50.txt` (V=50, E=65): `parse_graph` 5.15/5.28/5.35 us, `enumerate_cycles` 5.19/5.26/14.28 us, `resolve_cycles` 2.86/2.88/2.94 us, `all_source_reach_sched` 56.90/58.00/61.20 us, `write_analysis` 87.40/88.80/90.60 us
  - `graph2_complex_300.txt` (V=300, E=492): `parse_graph` 37.00/38.10/40.30 us, `enumerate_cycles` 34.50/35.40/36.30 us, `resolve_cycles` 18.80/31.70/35.80 us, `all_source_reach_sched` 852.10/860.70/1024.10 us, `write_analysis` 1195.00/1292.00/2131.50 us
  - `gen_chain_dag_1000` (V=1000, E=999): `parse_graph` 91.50/93.10/101.60 us, `resolve_cycles` 65.00/65.60/88.50 us, `all_source_reach_sched` 32794.70/34856.20/47677.90 us, `write_analysis` 49937.60/54051.90/76002.90 us
  - `gen_star_dag_1000` (V=1000, E=999): `parse_graph` 48.70/50.00/53.40 us, `resolve_cycles` 13.35/13.40/13.65 us, `all_source_reach_sched` 1768.10/1943.30/2326.00 us, `write_analysis` 2038.50/2125.20/4458.20 us
  - `gen_layered_dag_300` (V=300, E=12500): `parse_graph` 628.80/683.70/856.10 us, `resolve_cycles` 119.30/174.80/221.70 us, `all_source_reach_sched` 2943.30/3301.70/5424.40 us, `write_analysis` 4030.00/4435.90/5867.30 us
  - `gen_random_dag_1000_2000_seed103` (V=1000, E=2000): `parse_graph` 160.50/170.60/287.40 us, `resolve_cycles` 81.30/85.20/94.60 us, `all_source_reach_sched` 3417.50/3575.40/4348.40 us, `write_analysis` 3966.30/4264.30/5382.80 us
  - `gen_random_digraph_100_120_seed104` (V=100, E=120): `parse_graph` 9.18/9.32/10.38 us, `enumerate_cycles` 9.10/9.20/9.32 us, `resolve_cycles` 4.90/5.03/5.13 us, `all_source_reach_sched` 109.90/113.10/119.50 us, `write_analysis` 146.10/148.20/159.20 us
  - Full raw timings for all 16 workloads are in `runs/t09-eval/benchmark.txt`.
- Known limitations / failed approaches / unresolved blockers: None.
- Deviations or pending approvals: None.
- Next action, prerequisite or owner: `REV` audit of `T09-evaluation.md` and `runs/t09-eval/manifest.md` before PR merge into `develop` and `T10` report drafting.
- Documentation updated: `docs/handoffs/T09-evaluation.md`, `runs/t09-eval/manifest.md` (gitignored).


## Independent gate addendum (do not rewrite producer handoff)
- Role ID and distinct session label; actual model/effort if exposed: QA (independent subagent session `648d2b7e-dd2a-459f-97dd-3bf7ea73f63e`)
- Producer session / prior handoff path: `crates/graph-cli/examples/benchmark.rs` (`33f53e9`; IMP session `f01e5b31-7c86-4daf-af03-c2db7ee7d0d0`)
- Reviewed base and exact head, or artifact SHA-256: base `734871b`, candidate source head `33f53e9`, handoff head `1fcdd7a` (`feat/20-evaluation-outputs`)
- Scope / exact checks and evidence paths: Full workspace gates (`fmt`, `clippy -- -D warnings`, `test` 67 passed, `build --release`), official UTF-8 stdout capture (`output_graph1.txt` SHA-256 `13ACF297B98D6FDF83B83198461A13202DC4EEC9D831E2C2C35CFF3AFC2D2DCC`, `output_graph2.txt` SHA-256 `5EC717C543FE7C5543C0E50885630CEEBA143DC7EAA7A43BD800672E395B65D2`), repeat byte-identity, `verification/compare_output.py` (`PASS` on both), and D49 benchmark run (`runs/t09-eval/benchmark.txt`, `runs/t09-eval/manifest.md`).
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: REV audit of `benchmark.rs` and T09 evaluation evidence.

### REV Gate
- Role ID and distinct session label; actual model/effort if exposed: REV (independent subagent session `3c6ed9dd-5ec4-42d4-8daa-d72109d7e603`)
- Producer session / prior handoff path: `docs/handoffs/T09-evaluation.md` (`1fcdd7a`; QA session `648d2b7e-dd2a-459f-97dd-3bf7ea73f63e`)
- Reviewed base and exact head, or artifact SHA-256: base `734871b`, candidate source head `33f53e9`, handoff head `1fcdd7a` (`feat/20-evaluation-outputs`)
- Scope / exact checks and evidence paths: Audited `crates/graph-cli/examples/benchmark.rs`, `docs/handoffs/T09-evaluation.md`, `runs/t09-eval/manifest.md`, and `runs/t09-eval/benchmark.txt` against `D49`, `docs/testing-and-evaluation.md`, `docs/reproducibility.md`, and `docs/master-plan.md` (T09). Verified `#![forbid(unsafe_code)]`, zero new deps, phase-by-phase timing without double-counting, in-memory sink labeling, exact reachability-loss counts, SHA-256 digests, and benchmark timings.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: ORCH to mark T09 `VERIFIED` and integrate `feat/20-evaluation-outputs` into `develop` via PR (#20). Prior QA evidence retained.
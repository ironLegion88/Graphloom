# Handoff — T02 Input parsing

- Task/issue/PR: T02 / GitHub issue `#6`
- State: implemented
- Branch, HEAD, base revision, dirty state: `feat/6-input-parser`, `1a64415`, base `1958382`, clean
- Scope and approved decisions: D37–D41, `specification.md` input format, `architecture-and-contracts.md` CLI `graph-cli` section. Buffered line-by-line `BufRead` parser and file loader with strict ASCII nonnegative decimal `usize` parsing, header/record count enforcement, and structured errors (`ParseError`, `LoadError`) retaining physical line numbers and `io::Error` sources.
- Actual changes and paths/symbols:
  - `crates/graph-cli/src/input.rs`: `parse_graph`, `load_graph`, `ParseError`, `LoadError`
  - `crates/graph-cli/src/lib.rs`: `#![forbid(unsafe_code)]`, `pub mod input;`, re-exports `LoadError`, `ParseError`, `load_graph`, `parse_graph`
  - `crates/graph-cli/tests/input_parser.rs`: 17 integration tests covering `graph1_simple_50.txt` (50 nodes, 65 edges), `graph2_complex_300.txt` (300 nodes, 492 edges), whitespace/CRLF/trailing blank lines, missing final newline, isolated-node graph, zero-node graph, empty input, blank header/interior lines, negative/plus/non-integer tokens, `usize` overflow, wrong token counts, duplicate edges with physical line, fewer/extra edge records, invalid endpoints, missing file `LoadError::Io` source, and `ParseError::Io` source
  - `docs/repository-map.md`: updated CLI row with `src/input.rs` and `tests/input_parser.rs`
- Exact verification commands, results/exit status and evidence paths:
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0
  - `cargo test --workspace --all-targets --locked`: exit 0 (`graph-cli` `cli_smoke` 1 passed, `input_parser` 17 passed; `graph-core` unit 2 passed, `graph_core` 8 passed; `graph-algorithms` 0 passed)
  - `cargo build --workspace --release --locked`: exit 0
- Known limitations / failed approaches / unresolved blockers: none
- Deviations or pending approvals (do not silently change approved contract): none
- Next action, prerequisite or owner: independent REV and QA gates on `feat/6-input-parser` before integration into `develop`
- Documentation updated: `docs/repository-map.md`

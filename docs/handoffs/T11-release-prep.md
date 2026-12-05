# Handoff — T11 Release and submission preparation

- Task/issue/PR: `T11` / GitHub issue `#25` / PR pending
- State: implemented (PACK assembled draft archive; awaiting independent `REL` verification and owner approval)
- Branch, HEAD, base revision, dirty state: `chore/25-release-prep`, source HEAD `1f740c0` (handoff commit follows), clean working tree (`runs/` and `output_graph*.txt` are gitignored)
- Scope and approved decisions: Assemble reproducible draft submission ZIP from verified `develop` revision `1f740c0`, including Cargo workspace, lockfile, toolchain pin, README, all 3 crates (source, tests, examples), supplied & generated graph fixtures, verification oracle/reference JSONs, exact official outputs (`output_graph1.txt`, `output_graph2.txt`), LaTeX source & compiled report (`report/main.tex`, `report/Graphloom-Report.pdf`), and public design/spec docs; excluding `target/`, `.git/`, `.venv/`, `runs/`, `docs/references/`, `docs/handoffs/`, `prompts/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `PACKAGE-NOTES.md`, and secrets.
- Actual changes and paths/symbols:
  - Local gitignored draft archive: `runs/t11-release/Graphloom-submission-draft.zip` (`711,688` bytes, `63` files, SHA-256 `49FF0174D5164F7D5484629118429A1A0D3E915FE495B144497F92138087C1AE`)
  - Tracked handoff: `docs/handoffs/T11-release-prep.md`
- Exact verification commands, results/exit status and evidence paths (PACK pre-checks on `1f740c0`):
  - `cargo fmt --all -- --check`: exit 0
  - `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`: exit 0
  - `cargo test --workspace --all-targets --locked`: exit 0 (`67 passed, 0 failed, 0 ignored`)
  - `cargo build --workspace --release --locked`: exit 0
  - `output_graph1.txt` SHA-256: `13ACF297B98D6FDF83B83198461A13202DC4EEC9D831E2C2C35CFF3AFC2D2DCC`
  - `output_graph2.txt` SHA-256: `5EC717C543FE7C5543C0E50885630CEEBA143DC7EAA7A43BD800672E395B65D2`
  - `report/Graphloom-Report.pdf` SHA-256: `1234D5154C04FC8F52ECCCF37CAD48A810056CB2452B4EC8F94DEB6AF7DBF99E`
- Known limitations / failed approaches / unresolved blockers:
  - Owner review/approval of `report/Graphloom-Report.pdf`, `Graphloom-submission-draft.zip`, and merging `develop` -> `main` remain required before any release tag or submission.
- Deviations or pending approvals: Pending explicit owner approval for `develop` -> `main` merge, tag/release, or submission.
- Next action, prerequisite or owner: Independent `REL` session to unpack `runs/t11-release/Graphloom-submission-draft.zip` into a clean temp directory, verify SHA-256, build/test/clippy, run root CLI commands, and compare outputs.
- Documentation updated: `docs/handoffs/T11-release-prep.md`.

## Independent gate addendum (do not rewrite producer handoff)
- Role ID and distinct session label; actual model/effort if exposed:
- Producer session / prior handoff path:
- Reviewed base and exact head, or artifact SHA-256:
- Scope / exact checks and evidence paths:
- Verdict: PASS | CHANGES_REQUIRED | BLOCKED | NOT_RUN (explicit exception is not PASS)
- Findings, severity and reproducer:
- Next role / task; prior evidence invalidated or retained with reason:

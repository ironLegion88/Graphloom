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
- Role ID and distinct session label; actual model/effort if exposed: REL (independent subagent session `e152a7a3-5ea1-46df-817d-018bbe730217`)
- Producer session / prior handoff path: `docs/handoffs/T11-release-prep.md` (`7cf287b`; PACK by ORCH)
- Reviewed base and exact head, or artifact SHA-256: `chore/25-release-prep` `7cf287b`; archive SHA-256 `49FF0174D5164F7D5484629118429A1A0D3E915FE495B144497F92138087C1AE` (`runs/t11-release/Graphloom-submission-draft.zip`, 63 entries)
- Scope / exact checks and evidence paths:
  - Verified archive SHA-256 and 63-entry inventory (confirmed absence of `target/`, `.git/`, `.venv/`, `runs/`, `docs/references/`, `docs/handoffs/`, `prompts/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `PACKAGE-NOTES.md`, `.env*`).
  - Unpacked into `$env:TEMP\graphloom-rel-check` and ran: `cargo fmt --all -- --check` (exit 0), `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` (exit 0), `cargo test --workspace --all-targets --locked` (exit 0; 67 passed, 0 failed, 0 ignored), `cargo build --workspace --release --locked` (exit 0).
  - Ran `cargo run --release --locked -- graph1_simple_50.txt` and `graph2_complex_300.txt` inside unpacked archive; stdout SHA-256 matched `output_graph1.txt` (`13ACF297B98D6FDF83B83198461A13202DC4EEC9D831E2C2C35CFF3AFC2D2DCC`) and `output_graph2.txt` (`5EC717C543FE7C5543C0E50885630CEEBA143DC7EAA7A43BD800672E395B65D2`) byte-for-byte; `report/Graphloom-Report.pdf` SHA-256 matched `1234D5154C04FC8F52ECCCF37CAD48A810056CB2452B4EC8F94DEB6AF7DBF99E`.
  - Cleaned up `$env:TEMP\graphloom-rel-check`.
- Verdict: PASS
- Findings, severity and reproducer: None.
- Next role / task; prior evidence invalidated or retained with reason: ORCH to mark T11 `VERIFIED`, integrate `chore/25-release-prep` into `develop` via PR (#25), and await explicit owner approval for `develop` -> `main` merge, tag/release, or course submission.


### Archive Refresh (post-T10 ToC removal)
- Source revision: `d4ef0e8` (`develop`, after PR #28)
- Refreshed archive: `runs/t11-release/Graphloom-submission-draft.zip` (`709,575` bytes, `63` files, SHA-256 `E11D6849B25F2698B6DC4CD32E84C5D3F5E5E17AE9F2B309A264CFC2C0D5772E`)
- Updated `report/Graphloom-Report.pdf` SHA-256: `A6465CBD4986CECE97C9DF3D04C2110183714162A1C81DC014C589A59C265F71` (12 pages, 605,489 bytes)
- Pending: Independent `REL` re-verification of refreshed archive digest and contents.

### Archive Refresh (post-T10 ToC removal)
- Source revision: `d4ef0e8` (`develop`, after PR #28)
- Refreshed archive: `runs/t11-release/Graphloom-submission-draft.zip` (`709,575` bytes, `63` files, SHA-256 `E11D6849B25F2698B6DC4CD32E84C5D3F5E5E17AE9F2B309A264CFC2C0D5772E`)
- Updated `report/Graphloom-Report.pdf` SHA-256: `A6465CBD4986CECE97C9DF3D04C2110183714162A1C81DC014C589A59C265F71` (12 pages, 605,489 bytes)
- Pending: Independent `REL` re-verification of refreshed archive digest and contents.

### REL Addendum (post-ToC removal refresh)
- Role ID and distinct session label: REL (independent subagent session `a71e1126-6814-440b-9d54-c51e6b21f9ab`)
- Reviewed base and exact head: `chore/25-refresh-archive` `26fbaaf`; archive SHA-256 `E11D6849B25F2698B6DC4CD32E84C5D3F5E5E17AE9F2B309A264CFC2C0D5772E` (`63` entries)
- Scope / checks: Verified archive SHA-256 and 63-entry inventory (no forbidden/private paths), unpacked into `$env:TEMP\graphloom-rel-check-2`, verified `report/Graphloom-Report.pdf` SHA-256 (`A6465CBD4986CECE97C9DF3D04C2110183714162A1C81DC014C589A59C265F71`), ran `fmt`/`clippy`/`test`(67)/`build --release`, and verified byte-identical `output_graph1.txt` (`13ACF297...`) and `output_graph2.txt` (`5EC717C5...`) CLI reproductions. Cleaned up temp dir.
- Verdict: PASS
- Findings: None.
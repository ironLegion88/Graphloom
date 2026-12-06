# Start here

**Snapshot: T00–T11 verified on `develop` (release prep PR #25), 2026-12-05.** Cargo workspace (`graph-core`, `graph-algorithms`, `graph-cli`) is implemented and verified on Rust `1.98.1` (`rust-toolchain.toml`, edition `2024`, resolver `3`), with 67 passing workspace tests, independent `networkx==3.6.1` oracle regeneration (`T08`), official UTF-8 outputs and D49 benchmarks (`T09`), compiled 12-page technical report (`report/Graphloom-Report.pdf`, `T10`), and independently verified draft submission archive (`runs/t11-release/Graphloom-submission-draft.zip`, `T11`). Pending: explicit owner review/approval for merging `develop` into `main` and course submission.

## What this is
A future graph algorithm experimentation and visual learning platform. First release is the CS-2102 Assignment 6 evaluator; deadline 6 Dec 2026 23:59 per evaluation document. General inputs, assignment-oriented trade-offs. Approved D01-C (small Cargo workspace) and all original recommendations D02–D50. Long-term alternatives preserved, not implemented. Project identity is Graphloom (`graphloom`); see `identity.md`. Future product naming and visual design are deferred.

## Navigation
- Governance and session entry: `../AGENTS.md`.
- Task states and dependencies: `master-plan.md`. Current integration snapshot belongs here; don't duplicate the full tracker.
- Requirements/behavior: `specification.md`; source PDFs in `references/`.
- Exact crate/API/ownership: `architecture-and-contracts.md`; algorithms and proofs: `algorithms.md`.
- Choices and comparisons: `design-decisions.md` (D01–D50); no need to read all for each task.
- Navigation: `repository-map.md`; correctness and benchmarks: `testing-and-evaluation.md`; commands and evidence: `reproducibility.md`.
- Reference checks: `../verification/reference/` and `../verification/oracle.py`; regenerate before relying on them. They are not official output files.
- Mandatory roles and gate protocol: `agent-workflow.md`; identity: `identity.md`. All tasks T00–T10 have passed their independent `REV`/`QA`/`RREV` gates (`handoffs/T00-bootstrap.md` through `handoffs/T10-report.md`).
- Handoff format: `handoff-template.md`; report: `report-guide.md`; future: `roadmap.md`.
- Prompt templates in `../prompts/`. Start with bootstrap; subsequent task prompts are independent of previous sessions.

## Blockers / approvals
- GitHub remote `https://github.com/ironLegion88/Graphloom` with `main` and `develop` is active; merging into `main`, deleting remote branches, tags/releases, public distribution, and course submission require explicit owner approval.
- `docs/references/FleetMesh-Report(2).pdf` is present locally (gitignored) and was used as a style reference for T10. Keep private and exclude from public/submission archives.
- Toolchain `1.98.1` is pinned in `rust-toolchain.toml`; `rand = "0.10.4"` and `rand_chacha = "0.10.0"` are selected for T06 (deferred from `Cargo.toml` until T06).
- Review D19/D20 effects: with ascending DFS roots/neighbors, graph1 removes 5 edges (not necessarily the shared 18→10 edge), graph2 removes 21; full independent details in reference JSON. No semantics-preserving claim. The earlier discussion's cycle counts are reproduced; graph1 has 11 cyclic nodes, graph2 82.
- Report must reflect the actual final revision, with honest AI assistance statement. Agent produces compiled draft; human reviews and approves; no submission action.

## Update protocol
After integrated work record date, integrated revision, current milestone, checks/results and next actionable task here. Individual branches update their task record/handoff. Do not label unverified code as verified. Keep this page short.

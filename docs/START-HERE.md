# Start here

**Snapshot: prepared for bootstrap, 2026-12-04.** No Rust code, Git repo, remote, issues, tests of Rust, release, report or official output exists in this package. The supplied oracle data is independent Python reference evidence, not Rust output. Current milestone M00, all tasks pending. Known-good Rust commit: none. Active branch: none. Next: M00 only, then report readiness; do not start algorithm implementation during bootstrap.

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
- Mandatory roles and gate protocol: `agent-workflow.md`; identity: `identity.md`. Bootstrap is producer only; arrange independent review and QA before T01.
- Handoff format: `handoff-template.md`; report: `report-guide.md`; future: `roadmap.md`.
- Prompt templates in `../prompts/`. Start with bootstrap; subsequent task prompts are independent of previous sessions.

## Blockers / approvals
- Graphloom is selected. No remote URL, visibility or authenticated GitHub session assumed. Use local setup; ask for remote creation/initial protected-branch commit authorization; no public distribution without permission.
- Full FleetMesh reference PDF bytes could not be exported from the prior upload. Copy the local final `FleetMesh-Report(2).pdf` into `docs/references/` before report drafting (local only unless distribution allowed). `report-guide.md` already records observed style. Original PDFs and graph files are included.
- Toolchain and RNG versions are to be selected at M00 from verified installed/supported stable versions and recorded. No speculative version. Resolve exact pin and lockfile before implementation.
- Review D19/D20 effects: with ascending DFS roots/neighbors, graph1 removes 5 edges (not necessarily the shared 18→10 edge), graph2 removes 21; full independent details in reference JSON. No semantics-preserving claim. The earlier discussion's cycle counts are reproduced; graph1 has 11 cyclic nodes, graph2 82.
- Report must reflect the actual final revision, with honest AI assistance statement. Agent produces compiled draft; human reviews and approves; no submission action.

## Update protocol
After integrated work record date, integrated revision, current milestone, checks/results and next actionable task here. Individual branches update their task record/handoff. Do not label unverified code as verified. Keep this page short.

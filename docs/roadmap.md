# Long-term vision — not v1 requirements

Goal: a Rust-backed graph algorithm experimentation framework and visual playground/learning platform where people create/import/generate graphs, select algorithms and representations, step through traversal/decision events, compare performance, inspect state and learn the reasoning behind results. Project identity: Graphloom. Proposed product family and deferred design vocabulary in `identity.md`. Assignment first; no speculative GUI scaffolding.

| Horizon | Target | Examples / triggers |
|---|---|---|
| v1 | Assignment-oriented reusable foundation | Approved D01–D50; general sparse digraphs, complete cycles, deterministic repair, scheduling, verified outputs |
| v2 | Experimentation | Baselines vs optimized alternatives; CSR/matrix/hash storage, iterator traits, newtype IDs, iterative DFS, Tarjan/Gabow, Johnson, Kahn scheduling, multiple repair policies, resource limits/streaming, comparative benchmark harness |
| v3 | Playground and learning | Graph editor, deterministic replay and stepping, animation, pseudocode and state inspection, explanations and examples, graph generators, algorithm selection and comparison, export/import |
| Later | Wider graph systems | Directed/undirected, weights/payloads, multigraphs, incremental graph changes, shortest paths, MST, flows, coloring, dynamic scheduling, native/web/WASM or service integration |

Future architecture idea, not frozen:
```mermaid
flowchart TD
  UI[Editor / visualizer / learning / experiments] --> Interface[Platform interface: TBD]
  Interface --> Engine[Algorithm selection, traces, benchmark harness]
  Engine --> Rust[Core representations and graph algorithms]
```
Key future problem: instrumentation without perturbing algorithm results/benchmark timings. Consider optional event sink, algorithm stepper/state machine, structured event traces (discover, explore, push/pop, classify edge, low-link, batch readiness), replay determinism and separation of instrumented vs uninstrumented performance. Do not implement now. Consider graph representation independence (D31-D), arbitrary labels and memory resource bounds only after requirements. Bench across size, density, cyclic SCC size, degree distribution, depth/width, connectivity; no universal single representation. Build correct baseline first, benchmark alternatives with same semantics/input and independent oracle. Do not treat assignment-specific policy as universal dependency behavior. Preserve v1 as immutable release revision once authorized. Record proposed extension as issue/roadmap entry rather than scope creep.

#!/usr/bin/env python3
"""Development-only reference; never produces official evaluator stdout."""
import argparse
import hashlib
import json
from collections import Counter
from pathlib import Path

import networkx as nx


def read_graph(path):
    records = path.read_text(encoding="utf-8").splitlines()
    n, m = map(int, records[0].split())
    edges = [tuple(map(int, line.split())) for line in records[1:m + 1]]
    assert n >= 0 and m >= 0 and len(edges) == m
    assert all(not line.strip() for line in records[m + 1:])
    assert all(len(e) == 2 and all(0 <= x < n for x in e) for e in edges)
    assert len(set(edges)) == m
    graph = nx.DiGraph()
    graph.add_nodes_from(range(n))
    graph.add_edges_from(edges)
    return graph


def canonical(cycle):
    i = cycle.index(min(cycle))
    return cycle[i:] + cycle[:i]


def repair(graph):
    # Independently implement the specified policy using an explicit DFS frame stack.
    color = dict.fromkeys(graph, 0)
    removed = []
    for root in sorted(graph):
        if color[root]:
            continue
        color[root] = 1
        stack = [(root, iter(sorted(graph[root])))]
        while stack:
            u, neighbors = stack[-1]
            v = next(neighbors, None)
            if v is None:
                color[u] = 2
                stack.pop()
            elif color[v] == 1:
                removed.append((u, v))
            elif color[v] == 0:
                color[v] = 1
                stack.append((v, iter(sorted(graph[v]))))
    resolved = graph.copy()
    resolved.remove_edges_from(removed)
    assert nx.is_directed_acyclic_graph(resolved)
    return resolved, sorted(removed)


def inspect(path):
    g = read_graph(path)
    components = sorted((sorted(c) for c in nx.strongly_connected_components(g)), key=lambda c: c[0])
    cyclic = [c for c in components if len(c) > 1 or g.has_edge(c[0], c[0])]
    cycles = sorted(canonical(list(c)) for c in nx.simple_cycles(g))
    h, removed = repair(g)
    original_reach = [sorted(nx.descendants(g, s)) for s in sorted(g)]
    resolved_reach = [sorted(nx.descendants(h, s)) for s in sorted(h)]
    schedules = []
    for s in sorted(h):
        affected = set(resolved_reach[s]) | {s}
        levels = [sorted(batch) for batch in nx.topological_generations(h.subgraph(affected))]
        assert levels[0] == [s]
        assert sorted(x for batch in levels[1:] for x in batch) == resolved_reach[s]
        schedules.append({"source": s, "batches": levels[1:]})
    return {
        "kind": "independent_reference_not_rust_output",
        "networkx_version": nx.__version__,
        "input": path.name,
        "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        "nodes": len(g), "edges": g.number_of_edges(),
        "isolates": sorted(nx.isolates(g)),
        "self_loops": sorted(nx.selfloop_edges(g)),
        "weak_components": nx.number_weakly_connected_components(g),
        "max_out_degree": max(dict(g.out_degree()).values(), default=0),
        "max_in_degree": max(dict(g.in_degree()).values(), default=0),
        "sccs": components, "cyclic_sccs": cyclic,
        "cyclic_node_count": sum(map(len, cyclic)),
        "cycles": cycles, "cycle_length_counts": dict(sorted(Counter(map(len, cycles)).items())),
        "original_reachable_pairs": sum(map(len, original_reach)),
        "max_original_reachable": max(map(len, original_reach), default=0),
        "removed_edges": removed, "resolved_edges": h.number_of_edges(),
        "resolved_reachable_pairs": sum(map(len, resolved_reach)),
        "changed_sources": [s for s, (a, b) in enumerate(zip(original_reach, resolved_reach)) if a != b],
        "original_reachability": original_reach,
        "resolved_reachability": resolved_reach,
        "schedules": schedules,
        "max_batches": max((len(x["batches"]) for x in schedules), default=0),
        "max_batch_width": max((len(b) for x in schedules for b in x["batches"]), default=0),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("graphs", nargs="+", type=Path)
    args = parser.parse_args()
    if len({p.stem for p in args.graphs}) != len(args.graphs):
        parser.error("graph basenames must be distinct")
    args.out.mkdir(parents=True, exist_ok=True)
    for p in args.graphs:
        target = args.out / (p.stem + ".json")
        if target.exists():
            parser.error(f"refusing to overwrite {target}")
        result = inspect(p)
        with target.open("x", encoding="utf-8", newline="\n") as out:
            json.dump(result, out, indent=2)
            out.write("\n")
        print(f"Reference only: {p.name}: {len(result['cycles'])} cycles, "
              f"{len(result['removed_edges'])} removals; {target}")


if __name__ == "__main__":
    main()

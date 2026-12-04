#!/usr/bin/env python3
"""Compare actual Rust stdout against the independent reference and output contract."""
import argparse
import json
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def compare(reference, output):
    require(output.endswith("\n"), "missing final newline")
    # Blank lines are presentation only. Every nonblank record must be consumed.
    lines = iter(line for line in output.splitlines() if line.strip())

    def take(expected):
        actual = next(lines, None)
        require(actual == expected, f"expected {expected!r}; got {actual!r}")

    take("DIRECTED GRAPH ANALYSIS")
    take(f"Nodes: {reference['nodes']}")
    take(f"Edges: {reference['edges']}")
    take("CYCLE DETECTION")
    cycles = reference["cycles"]
    take(f"Simple cycles found: {len(cycles)}")
    if not cycles:
        take("Graph is acyclic.")
    for i, cycle in enumerate(cycles, 1):
        take(f"Cycle {i}: " + " -> ".join(map(str, cycle + [cycle[0]])))
    take("CYCLE RESOLUTION")
    take("Policy: DFS back-edge removal")
    take(f"Removed edges: {len(reference['removed_edges'])}")
    for u, v in reference["removed_edges"]:
        take(f"  {u} -> {v}")
    take(f"Remaining edges: {reference['resolved_edges']}")
    take("Resolved graph is acyclic: yes")
    take(f"Original reachable pairs: {reference['original_reachable_pairs']}")
    take(f"Resolved reachable pairs: {reference['resolved_reachable_pairs']}")
    take(f"Sources with changed reachable sets: {len(reference['changed_sources'])}")
    take("REFRESH SCHEDULES")
    take("Schedules are calculated on the resolved DAG.")
    for item in reference["schedules"]:
        take(f"Source: {item['source']}")
        if not item["batches"]:
            take("  No dependent nodes.")
        for step, batch in enumerate(item["batches"], 1):
            take(f"  Step {step}: [" + ", ".join(map(str, batch)) + "]")
    require(next(lines, None) is None, "unexpected extra output after final source")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("reference", type=Path)
    p.add_argument("actual_stdout", type=Path)
    args = p.parse_args()
    try:
        ref = json.loads(args.reference.read_text(encoding="utf-8"))
        require(ref.get("kind") == "independent_reference_not_rust_output", "unexpected reference kind")
        compare(ref, args.actual_stdout.read_text(encoding="utf-8"))
    except (ValueError, OSError, KeyError, TypeError) as exc:
        p.exit(1, f"Verification failed: {exc}\n")
    print(f"PASS: {args.actual_stdout} matches all expected cycles, removals, counts and per-source batches")


if __name__ == "__main__":
    main()

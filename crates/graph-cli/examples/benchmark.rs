//! Reproducible phase-by-phase benchmark harness for Graphloom (D49).
//!
//! Measures parsing/construction, cycle existence, SCC decomposition, cycle
//! enumeration (with an explicit cyclic-SCC guard to prevent uncontrolled
//! combinatorial blowup), DFS back-edge repair + DAG validation, single-source
//! reachability/scheduling, all-source reachability/scheduling, and in-memory
//! plain-text formatting (`Vec<u8>` sink, no disk or terminal I/O).
//!
//! Run in release mode from the workspace root:
//!   `cargo run --release -p graph-cli --example benchmark`

#![forbid(unsafe_code)]

#[allow(dead_code)]
mod generator;

use std::env;
use std::fs;
use std::hint::black_box;
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use generator::{
    SelfLoopPolicy, chain_dag, layered_dag, random_dag, random_directed_graph, star_dag,
    write_graph_text,
};
use graph_algorithms::{
    enumerate_cycles, has_cycle, reachable_from, refresh_schedule, resolve_cycles,
    strongly_connected_components,
};
use graph_cli::{parse_graph, write_analysis};
use graph_core::{Graph, NodeId};

const DEFAULT_WARMUPS: usize = 3;
const DEFAULT_ITERATIONS: usize = 11;
const DEFAULT_MAX_CYCLIC_SCC: usize = 32;
const TARGET_SAMPLE_NANOS: u128 = 50_000;
const MAX_BATCH_SIZE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SuiteFilter {
    All,
    Fixtures,
    Generated,
}

impl SuiteFilter {
    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "all" => Ok(Self::All),
            "fixtures" => Ok(Self::Fixtures),
            "generated" => Ok(Self::Generated),
            _ => Err(format!(
                "invalid --suite '{raw}' (expected all, fixtures, or generated)"
            )),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Fixtures => "fixtures",
            Self::Generated => "generated",
        }
    }
}

#[derive(Debug, Clone)]
struct BenchConfig {
    warmups: usize,
    iterations: usize,
    suite: SuiteFilter,
    max_cyclic_scc: usize,
}

impl Default for BenchConfig {
    fn default() -> Self {
        Self {
            warmups: DEFAULT_WARMUPS,
            iterations: DEFAULT_ITERATIONS,
            suite: SuiteFilter::All,
            max_cyclic_scc: DEFAULT_MAX_CYCLIC_SCC,
        }
    }
}

struct Workload {
    name: String,
    source_desc: String,
    bytes: Vec<u8>,
}

struct TimingStats {
    min_ns: f64,
    median_ns: f64,
    max_ns: f64,
    batch_size: usize,
}

enum PhaseResult {
    Measured(TimingStats),
    Skipped { reason: String },
}

struct GraphMetrics {
    nodes: usize,
    edges: usize,
    cyclic: bool,
    scc_count: usize,
    cyclic_scc_count: usize,
    max_cyclic_scc_size: usize,
    cycles_count: Option<usize>,
    removed_edges: usize,
    orig_other_reachable_pairs: usize,
    repaired_other_reachable_pairs: usize,
    changed_sources: usize,
    rep_source: NodeId,
    max_batches: usize,
    max_batch_width: usize,
}

fn print_usage() {
    eprintln!(
        "Usage:
  benchmark [OPTIONS]

Options:
  --warmups <N>         Warmup iterations per phase (default: {DEFAULT_WARMUPS}, min: 3)
  --iterations <N>      Measured iterations per phase (default: {DEFAULT_ITERATIONS}, min: 11)
  --suite <SUITE>       Workload suite: all | fixtures | generated (default: all)
  --max-cyclic-scc <N>  Skip enumerate_cycles and write_analysis if largest cyclic SCC > N nodes (default: {DEFAULT_MAX_CYCLIC_SCC})
  --help                Show this help message"
    );
}

fn parse_usize_arg(flag: &str, value: Option<String>) -> Result<usize, String> {
    let raw = value.ok_or_else(|| format!("missing value for {flag}"))?;
    raw.parse::<usize>()
        .map_err(|e| format!("invalid integer for {flag} ('{raw}'): {e}"))
}

fn parse_args() -> Result<Option<BenchConfig>, String> {
    let mut cfg = BenchConfig::default();
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage();
                return Ok(None);
            }
            "--warmups" => {
                cfg.warmups = parse_usize_arg("--warmups", args.next())?;
            }
            "--iterations" => {
                cfg.iterations = parse_usize_arg("--iterations", args.next())?;
            }
            "--suite" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing value for --suite".to_owned())?;
                cfg.suite = SuiteFilter::parse(&raw)?;
            }
            "--max-cyclic-scc" => {
                cfg.max_cyclic_scc = parse_usize_arg("--max-cyclic-scc", args.next())?;
            }
            other => {
                return Err(format!("unknown argument '{other}' (use --help for usage)"));
            }
        }
    }

    if cfg.warmups < 3 {
        return Err(format!(
            "--warmups must be at least 3 per D49 (got {})",
            cfg.warmups
        ));
    }
    if cfg.iterations < 11 {
        return Err(format!(
            "--iterations must be at least 11 per D49 (got {})",
            cfg.iterations
        ));
    }

    Ok(Some(cfg))
}

fn workspace_root() -> PathBuf {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(Path::parent)
        .unwrap_or(manifest_dir)
        .to_path_buf()
}

fn load_fixture_workload(root: &Path, rel_path: &str) -> Result<Workload, String> {
    let full_path = root.join(rel_path);
    let bytes = fs::read(&full_path)
        .map_err(|e| format!("failed to read fixture '{}': {e}", full_path.display()))?;
    Ok(Workload {
        name: rel_path.to_owned(),
        source_desc: format!("file:{rel_path}"),
        bytes,
    })
}

fn serialize_generated(name: &str, source_desc: String, graph: &Graph) -> Result<Workload, String> {
    let mut bytes = Vec::new();
    write_graph_text(&mut bytes, graph)
        .map_err(|e| format!("failed to serialize '{name}': {e}"))?;
    Ok(Workload {
        name: name.to_owned(),
        source_desc,
        bytes,
    })
}

fn build_workloads(cfg: &BenchConfig) -> Result<Vec<Workload>, String> {
    let root = workspace_root();
    let mut workloads = Vec::new();

    if matches!(cfg.suite, SuiteFilter::All | SuiteFilter::Fixtures) {
        let fixture_paths = [
            "graph1_simple_50.txt",
            "graph2_complex_300.txt",
            "data/generated/structured_mixed_56.txt",
            "data/generated/random_digraph_50_50_seed42.txt",
            "data/generated/random_dag_50_65_seed43.txt",
            "data/generated/random_dag_300_492_seed44.txt",
            "data/generated/targeted_overlapping_cycles.txt",
        ];
        for path in fixture_paths {
            workloads.push(load_fixture_workload(&root, path)?);
        }
    }

    if matches!(cfg.suite, SuiteFilter::All | SuiteFilter::Generated) {
        for n in [50usize, 300, 1000] {
            let g = chain_dag(n).map_err(|e| e.to_string())?;
            workloads.push(serialize_generated(
                &format!("gen_chain_dag_{n}"),
                format!("chain_dag(N={n})"),
                &g,
            )?);
        }

        for n in [50usize, 300, 1000] {
            let g = star_dag(n).map_err(|e| e.to_string())?;
            workloads.push(serialize_generated(
                &format!("gen_star_dag_{n}"),
                format!("star_dag(N={n})"),
                &g,
            )?);
        }

        let layered_specs: &[(&str, &[usize])] = &[
            ("gen_layered_dag_50", &[10, 10, 10, 10, 10]),
            ("gen_layered_dag_300", &[50, 50, 50, 50, 50, 50]),
        ];
        for (name, layers) in layered_specs {
            let g = layered_dag(layers).map_err(|e| e.to_string())?;
            workloads.push(serialize_generated(
                name,
                format!("layered_dag(layers={layers:?})"),
                &g,
            )?);
        }

        for (n, m, seed) in [
            (50usize, 65usize, 101u64),
            (300, 492, 102),
            (1000, 2000, 103),
        ] {
            let g = random_dag(n, m, seed).map_err(|e| e.to_string())?;
            workloads.push(serialize_generated(
                &format!("gen_random_dag_{n}_{m}_seed{seed}"),
                format!("random_dag(N={n}, M={m}, seed={seed})"),
                &g,
            )?);
        }

        let g_digraph = random_directed_graph(100, 120, SelfLoopPolicy::Allow, 104)
            .map_err(|e| e.to_string())?;
        workloads.push(serialize_generated(
            "gen_random_digraph_100_120_seed104",
            "random_directed_graph(N=100, M=120, Allow, seed=104)".to_owned(),
            &g_digraph,
        )?);
    }

    Ok(workloads)
}

fn measure_phase<T, F>(warmups: usize, iterations: usize, mut op: F) -> Result<TimingStats, String>
where
    F: FnMut() -> Result<T, String>,
{
    let mut warmup_total = Duration::ZERO;
    for _ in 0..warmups {
        let start = Instant::now();
        let val = op()?;
        black_box(val);
        warmup_total += start.elapsed();
    }

    let avg_warmup_ns = warmup_total.as_nanos() / (warmups as u128).max(1);
    let batch_size = if avg_warmup_ns == 0 {
        MAX_BATCH_SIZE
    } else if avg_warmup_ns < TARGET_SAMPLE_NANOS {
        ((TARGET_SAMPLE_NANOS / avg_warmup_ns) as usize).clamp(1, MAX_BATCH_SIZE)
    } else {
        1
    };

    let mut samples_ns = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let start = Instant::now();
        for _ in 0..batch_size {
            let val = op()?;
            black_box(val);
        }
        let elapsed_ns = start.elapsed().as_nanos() as f64 / batch_size as f64;
        samples_ns.push(elapsed_ns);
    }

    samples_ns.sort_by(|a, b| a.total_cmp(b));
    let min_ns = samples_ns[0];
    let max_ns = samples_ns[samples_ns.len() - 1];
    let mid = samples_ns.len() / 2;
    let median_ns = if samples_ns.len() % 2 == 1 {
        samples_ns[mid]
    } else {
        (samples_ns[mid - 1] + samples_ns[mid]) / 2.0
    };

    Ok(TimingStats {
        min_ns,
        median_ns,
        max_ns,
        batch_size,
    })
}

fn compute_metrics(
    graph: &Graph,
    max_cyclic_scc: usize,
) -> Result<(GraphMetrics, Option<String>), String> {
    let nodes = graph.node_count();
    let edges = graph.edge_count();
    let cyclic = has_cycle(graph);
    let sccs = strongly_connected_components(graph);

    let mut cyclic_scc_count = 0usize;
    let mut max_cyclic_scc_size = 0usize;
    for scc in &sccs {
        let is_cyclic_scc = scc.len() > 1
            || (scc.len() == 1
                && graph
                    .neighbors(scc[0])
                    .is_some_and(|nbrs| nbrs.contains(&scc[0])));
        if is_cyclic_scc {
            cyclic_scc_count += 1;
            max_cyclic_scc_size = max_cyclic_scc_size.max(scc.len());
        }
    }

    let skip_reason = if cyclic && max_cyclic_scc_size > max_cyclic_scc {
        Some(format!(
            "largest cyclic SCC has {max_cyclic_scc_size} nodes (> --max-cyclic-scc {max_cyclic_scc})"
        ))
    } else {
        None
    };

    let cycles_count = if skip_reason.is_none() {
        Some(enumerate_cycles(graph).len())
    } else {
        None
    };

    let resolution = resolve_cycles(graph).map_err(|e| e.to_string())?;
    let dag = resolution.dag();
    let resolved_graph = dag.graph();
    let removed_edges = resolution.removed_edges().len();

    let mut orig_other_reachable_pairs = 0usize;
    let mut repaired_other_reachable_pairs = 0usize;
    let mut changed_sources = 0usize;
    let mut max_batches = 0usize;
    let mut max_batch_width = 0usize;
    let mut rep_source = 0usize;
    let mut found_non_isolated = false;

    for s in 0..nodes {
        if !found_non_isolated && graph.neighbors(s).is_some_and(|nbrs| !nbrs.is_empty()) {
            rep_source = s;
            found_non_isolated = true;
        }

        let orig = reachable_from(graph, s).map_err(|e| e.to_string())?;
        let rep = reachable_from(resolved_graph, s).map_err(|e| e.to_string())?;
        orig_other_reachable_pairs += orig.len();
        repaired_other_reachable_pairs += rep.len();
        if orig != rep {
            changed_sources += 1;
        }

        let sched = refresh_schedule(dag, s).map_err(|e| e.to_string())?;
        let batches = sched.batches();
        max_batches = max_batches.max(batches.len());
        for batch in batches {
            max_batch_width = max_batch_width.max(batch.len());
        }
    }

    let metrics = GraphMetrics {
        nodes,
        edges,
        cyclic,
        scc_count: sccs.len(),
        cyclic_scc_count,
        max_cyclic_scc_size,
        cycles_count,
        removed_edges,
        orig_other_reachable_pairs,
        repaired_other_reachable_pairs,
        changed_sources,
        rep_source,
        max_batches,
        max_batch_width,
    };

    Ok((metrics, skip_reason))
}

fn format_phase(name: &str, result: &PhaseResult) {
    match result {
        PhaseResult::Measured(stats) => {
            println!(
                "  {name:<34} min={:>9.2} us  median={:>9.2} us  max={:>9.2} us  (batch={})",
                stats.min_ns / 1000.0,
                stats.median_ns / 1000.0,
                stats.max_ns / 1000.0,
                stats.batch_size
            );
        }
        PhaseResult::Skipped { reason } => {
            println!("  {name:<34} SKIPPED ({reason})");
        }
    }
}

fn benchmark_workload(workload: &Workload, cfg: &BenchConfig) -> Result<(), String> {
    let graph = parse_graph(BufReader::new(Cursor::new(workload.bytes.as_slice())))
        .map_err(|e| format!("parse failed for '{}': {e}", workload.name))?;

    let (metrics, skip_reason) = compute_metrics(&graph, cfg.max_cyclic_scc)?;

    let parse_stats = measure_phase(cfg.warmups, cfg.iterations, || {
        let slice = black_box(workload.bytes.as_slice());
        parse_graph(BufReader::new(Cursor::new(slice))).map_err(|e| e.to_string())
    })?;

    let has_cycle_stats = measure_phase(cfg.warmups, cfg.iterations, || {
        Ok(has_cycle(black_box(&graph)))
    })?;

    let scc_stats = measure_phase(cfg.warmups, cfg.iterations, || {
        Ok(strongly_connected_components(black_box(&graph)))
    })?;

    let enum_phase = if let Some(ref reason) = skip_reason {
        PhaseResult::Skipped {
            reason: reason.clone(),
        }
    } else {
        PhaseResult::Measured(measure_phase(cfg.warmups, cfg.iterations, || {
            Ok(enumerate_cycles(black_box(&graph)))
        })?)
    };

    // resolve_cycles includes Dag::try_new validation; measured once without double-counting.
    let resolve_stats = measure_phase(cfg.warmups, cfg.iterations, || {
        resolve_cycles(black_box(&graph)).map_err(|e| e.to_string())
    })?;

    let resolution = resolve_cycles(&graph).map_err(|e| e.to_string())?;
    let dag = resolution.dag();
    let rep_source = metrics.rep_source;

    let single_source_stats = measure_phase(cfg.warmups, cfg.iterations, || {
        let g_ref = black_box(dag.graph());
        let s = black_box(rep_source);
        let reach = reachable_from(g_ref, s).map_err(|e| e.to_string())?;
        let sched = refresh_schedule(black_box(dag), s).map_err(|e| e.to_string())?;
        Ok((reach, sched))
    })?;

    let all_source_stats = measure_phase(cfg.warmups, cfg.iterations, || {
        let g_orig = black_box(&graph);
        let g_rep = black_box(dag.graph());
        let d_ref = black_box(dag);
        let mut total_pairs = 0usize;
        for s in 0..metrics.nodes {
            let orig = reachable_from(g_orig, s).map_err(|e| e.to_string())?;
            let rep = reachable_from(g_rep, s).map_err(|e| e.to_string())?;
            let sched = refresh_schedule(d_ref, s).map_err(|e| e.to_string())?;
            total_pairs += orig.len() + rep.len() + sched.batches().len();
        }
        Ok(total_pairs)
    })?;

    let mut sink = Vec::with_capacity(4096);
    let output_phase = if let Some(ref reason) = skip_reason {
        PhaseResult::Skipped {
            reason: reason.clone(),
        }
    } else {
        PhaseResult::Measured(measure_phase(cfg.warmups, cfg.iterations, || {
            sink.clear();
            write_analysis(&mut sink, black_box(&graph)).map_err(|e| e.to_string())?;
            Ok(sink.len())
        })?)
    };

    println!();
    println!("=== {} ({}) ===", workload.name, workload.source_desc);
    let cycles_str = match metrics.cycles_count {
        Some(c) => c.to_string(),
        None => "SKIPPED".to_owned(),
    };
    println!(
        "  metrics: V={} E={} has_cycle={} SCCs={} (cyclic={}, max_cyclic_scc={}) C={} removed={}",
        metrics.nodes,
        metrics.edges,
        metrics.cyclic,
        metrics.scc_count,
        metrics.cyclic_scc_count,
        metrics.max_cyclic_scc_size,
        cycles_str,
        metrics.removed_edges
    );
    println!(
        "  reach_sched: orig_pairs={} repaired_pairs={} changed_sources={} rep_source={} max_batches={} max_batch_width={}",
        metrics.orig_other_reachable_pairs,
        metrics.repaired_other_reachable_pairs,
        metrics.changed_sources,
        metrics.rep_source,
        metrics.max_batches,
        metrics.max_batch_width
    );
    format_phase("parse_graph", &PhaseResult::Measured(parse_stats));
    format_phase("has_cycle", &PhaseResult::Measured(has_cycle_stats));
    format_phase(
        "strongly_connected_components",
        &PhaseResult::Measured(scc_stats),
    );
    format_phase("enumerate_cycles", &enum_phase);
    format_phase(
        "resolve_cycles (repair+Dag)",
        &PhaseResult::Measured(resolve_stats),
    );
    format_phase(
        "single_source_reach_sched",
        &PhaseResult::Measured(single_source_stats),
    );
    format_phase(
        "all_source_reach_sched",
        &PhaseResult::Measured(all_source_stats),
    );
    format_phase("write_analysis (in-mem Vec<u8>)", &output_phase);

    Ok(())
}

fn run() -> Result<(), String> {
    let Some(cfg) = parse_args()? else {
        return Ok(());
    };

    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    println!("Graphloom Benchmark Harness (D49)");
    println!(
        "config: warmups={} iterations={} suite={} max_cyclic_scc={}",
        cfg.warmups,
        cfg.iterations,
        cfg.suite.as_str(),
        cfg.max_cyclic_scc
    );
    println!(
        "env: os={} arch={} profile={}",
        env::consts::OS,
        env::consts::ARCH,
        profile
    );
    println!(
        "note: timings use std::time::Instant + std::hint::black_box; write_analysis uses an in-memory Vec<u8> sink (no disk/terminal I/O)"
    );

    let workloads = build_workloads(&cfg)?;
    for workload in &workloads {
        benchmark_workload(workload, &cfg)?;
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("benchmark error: {err}");
            ExitCode::FAILURE
        }
    }
}

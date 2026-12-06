//! Example CLI for generating deterministic structured, targeted, and seeded random graphs.
//!
//! Default suite:
//!   `cargo run -p graph-cli --example generate_graphs -- --out-dir data/generated`
//!
//! Single graph:
//!   `cargo run -p graph-cli --example generate_graphs -- --kind random-digraph --nodes 50 --edges 50 --seed 42 --out data/generated/custom.txt`

mod generator;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use generator::{
    SelfLoopPolicy, random_dag, random_directed_graph, save_graph_file, structured_mixed_graph,
    targeted_overlapping_cycles,
};

const DEFAULT_OUT_DIR: &str = "data/generated";

fn print_usage() {
    eprintln!(
        "Usage:
  generate_graphs [--out-dir <DIR>]
  generate_graphs --kind <random-digraph|random-dag|structured-mixed|targeted-cycles> [OPTIONS] --out <FILE>

Options:
  --out-dir <DIR>       Output directory for the curated suite (default: data/generated)
  --kind <KIND>         Single-graph generator kind
  --nodes <N>           Vertex count for random generators
  --edges <M>           Edge count for random generators
  --seed <S>            64-bit seed for ChaCha20Rng (default: 42)
  --forbid-self-loops   Forbid self-loops in random-digraph (default: allow)
  --out <FILE>          Output file path for single-graph mode
  --help                Show this help message"
    );
}

fn parse_usize_arg(flag: &str, value: Option<String>) -> Result<usize, String> {
    let raw = value.ok_or_else(|| format!("missing value for {flag}"))?;
    raw.parse::<usize>()
        .map_err(|e| format!("invalid integer for {flag} ('{raw}'): {e}"))
}

fn parse_u64_arg(flag: &str, value: Option<String>) -> Result<u64, String> {
    let raw = value.ok_or_else(|| format!("missing value for {flag}"))?;
    raw.parse::<u64>()
        .map_err(|e| format!("invalid u64 seed for {flag} ('{raw}'): {e}"))
}

fn generate_curated_suite(out_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("failed to create '{}': {e}", out_dir.display()))?;

    let structured = structured_mixed_graph().map_err(|e| e.to_string())?;
    let structured_path = out_dir.join("structured_mixed_56.txt");
    save_graph_file(&structured_path, &structured)
        .map_err(|e| format!("failed to write '{}': {e}", structured_path.display()))?;
    println!(
        "generated {} (kind=structured-mixed, N={}, M={})",
        structured_path.display(),
        structured.node_count(),
        structured.edge_count()
    );

    let rand_digraph =
        random_directed_graph(50, 50, SelfLoopPolicy::Allow, 42).map_err(|e| e.to_string())?;
    let rand_digraph_path = out_dir.join("random_digraph_50_50_seed42.txt");
    save_graph_file(&rand_digraph_path, &rand_digraph)
        .map_err(|e| format!("failed to write '{}': {e}", rand_digraph_path.display()))?;
    println!(
        "generated {} (kind=random-digraph, N={}, M={}, self_loops=allow, seed=42, rng=ChaCha20Rng/rand_chacha-0.10.0)",
        rand_digraph_path.display(),
        rand_digraph.node_count(),
        rand_digraph.edge_count()
    );

    let rand_dag_50 = random_dag(50, 65, 43).map_err(|e| e.to_string())?;
    let rand_dag_50_path = out_dir.join("random_dag_50_65_seed43.txt");
    save_graph_file(&rand_dag_50_path, &rand_dag_50)
        .map_err(|e| format!("failed to write '{}': {e}", rand_dag_50_path.display()))?;
    println!(
        "generated {} (kind=random-dag, N={}, M={}, self_loops=forbid, seed=43, rng=ChaCha20Rng/rand_chacha-0.10.0)",
        rand_dag_50_path.display(),
        rand_dag_50.node_count(),
        rand_dag_50.edge_count()
    );

    let rand_dag_300 = random_dag(300, 492, 44).map_err(|e| e.to_string())?;
    let rand_dag_300_path = out_dir.join("random_dag_300_492_seed44.txt");
    save_graph_file(&rand_dag_300_path, &rand_dag_300)
        .map_err(|e| format!("failed to write '{}': {e}", rand_dag_300_path.display()))?;
    println!(
        "generated {} (kind=random-dag, N={}, M={}, self_loops=forbid, seed=44, rng=ChaCha20Rng/rand_chacha-0.10.0)",
        rand_dag_300_path.display(),
        rand_dag_300.node_count(),
        rand_dag_300.edge_count()
    );

    let targeted = targeted_overlapping_cycles().map_err(|e| e.to_string())?;
    let targeted_path = out_dir.join("targeted_overlapping_cycles.txt");
    save_graph_file(&targeted_path, &targeted)
        .map_err(|e| format!("failed to write '{}': {e}", targeted_path.display()))?;
    println!(
        "generated {} (kind=targeted-cycles, N={}, M={})",
        targeted_path.display(),
        targeted.node_count(),
        targeted.edge_count()
    );

    Ok(())
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut out_dir: Option<PathBuf> = None;
    let mut kind: Option<String> = None;
    let mut nodes: Option<usize> = None;
    let mut edges: Option<usize> = None;
    let mut seed: u64 = 42;
    let mut self_loops = SelfLoopPolicy::Allow;
    let mut out_file: Option<PathBuf> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            "--out-dir" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing value for --out-dir".to_owned())?;
                out_dir = Some(PathBuf::from(val));
            }
            "--kind" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing value for --kind".to_owned())?;
                kind = Some(val);
            }
            "--nodes" => nodes = Some(parse_usize_arg("--nodes", args.next())?),
            "--edges" => edges = Some(parse_usize_arg("--edges", args.next())?),
            "--seed" => seed = parse_u64_arg("--seed", args.next())?,
            "--forbid-self-loops" => self_loops = SelfLoopPolicy::Forbid,
            "--out" => {
                let val = args
                    .next()
                    .ok_or_else(|| "missing value for --out".to_owned())?;
                out_file = Some(PathBuf::from(val));
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
    }

    if let Some(kind_name) = kind {
        if out_dir.is_some() {
            return Err("--out-dir cannot be combined with --kind".to_owned());
        }
        let out_path = out_file.ok_or_else(|| "--out <FILE> is required with --kind".to_owned())?;
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create '{}': {e}", parent.display()))?;
        }

        let graph = match kind_name.as_str() {
            "random-digraph" => {
                let n = nodes.ok_or_else(|| "--nodes is required for random-digraph".to_owned())?;
                let m = edges.ok_or_else(|| "--edges is required for random-digraph".to_owned())?;
                random_directed_graph(n, m, self_loops, seed).map_err(|e| e.to_string())?
            }
            "random-dag" => {
                let n = nodes.ok_or_else(|| "--nodes is required for random-dag".to_owned())?;
                let m = edges.ok_or_else(|| "--edges is required for random-dag".to_owned())?;
                random_dag(n, m, seed).map_err(|e| e.to_string())?
            }
            "structured-mixed" => structured_mixed_graph().map_err(|e| e.to_string())?,
            "targeted-cycles" => targeted_overlapping_cycles().map_err(|e| e.to_string())?,
            other => return Err(format!("unknown generator kind '{other}'")),
        };

        save_graph_file(&out_path, &graph)
            .map_err(|e| format!("failed to write '{}': {e}", out_path.display()))?;
        println!(
            "generated {} (kind={}, N={}, M={})",
            out_path.display(),
            kind_name,
            graph.node_count(),
            graph.edge_count()
        );
        return Ok(());
    }

    if out_file.is_some() || nodes.is_some() || edges.is_some() {
        return Err("--out, --nodes, and --edges require --kind".to_owned());
    }

    let dir = out_dir.unwrap_or_else(|| PathBuf::from(DEFAULT_OUT_DIR));
    generate_curated_suite(&dir)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("generate_graphs error: {msg}");
            print_usage();
            ExitCode::FAILURE
        }
    }
}

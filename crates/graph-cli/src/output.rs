//! Deterministic plain-text analysis formatting for Graphloom CLI.

use std::error::Error;
use std::fmt;
use std::io::{self, Write};

use graph_algorithms::{
    AnalysisError, RefreshSchedule, enumerate_cycles, reachable_from, refresh_schedule,
    resolve_cycles,
};
use graph_core::Graph;

use crate::input::LoadError;

/// Errors produced by CLI graph loading, analysis, or output writing.
#[derive(Debug)]
pub enum CliError {
    /// Loading or parsing the input graph failed.
    Load(LoadError),
    /// Graph analysis or scheduling failed.
    Analysis(AnalysisError),
    /// Writing or flushing the output stream failed.
    Io(io::Error),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(err) => write!(f, "{err}"),
            Self::Analysis(err) => write!(f, "{err}"),
            Self::Io(err) => write!(f, "output I/O error: {err}"),
        }
    }
}

impl Error for CliError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Load(err) => Some(err),
            Self::Analysis(err) => Some(err),
            Self::Io(err) => Some(err),
        }
    }
}

impl From<LoadError> for CliError {
    fn from(err: LoadError) -> Self {
        Self::Load(err)
    }
}

impl From<AnalysisError> for CliError {
    fn from(err: AnalysisError) -> Self {
        Self::Analysis(err)
    }
}

impl From<io::Error> for CliError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Writes a single source's refresh schedule in deterministic plain-text format.
///
/// # Errors
/// Returns [`io::Error`] if writing to `writer` fails.
pub fn write_schedule(writer: &mut impl Write, schedule: &RefreshSchedule) -> io::Result<()> {
    writeln!(writer, "Source: {}", schedule.source())?;
    let batches = schedule.batches();
    if batches.is_empty() {
        writeln!(writer, "  No dependent nodes.")?;
        return Ok(());
    }

    for (idx, batch) in batches.iter().enumerate() {
        write!(writer, "  Step {}: [", idx + 1)?;
        for (pos, node) in batch.iter().enumerate() {
            if pos > 0 {
                write!(writer, ", ")?;
            }
            write!(writer, "{node}")?;
        }
        writeln!(writer, "]")?;
    }
    Ok(())
}

/// Runs complete cycle enumeration, deterministic DFS back-edge repair,
/// reachability comparison, and per-source refresh scheduling on `graph`,
/// streaming the full plain-text report to `writer` and flushing it.
///
/// # Errors
/// Returns [`CliError::Analysis`] if an analysis invariant fails, or
/// [`CliError::Io`] if writing or flushing fails.
pub fn write_analysis(writer: &mut impl Write, graph: &Graph) -> Result<(), CliError> {
    let node_count = graph.node_count();
    let edge_count = graph.edge_count();

    writeln!(writer, "DIRECTED GRAPH ANALYSIS")?;
    writeln!(writer, "Nodes: {node_count}")?;
    writeln!(writer, "Edges: {edge_count}")?;
    writeln!(writer)?;

    let cycles = enumerate_cycles(graph);
    writeln!(writer, "CYCLE DETECTION")?;
    writeln!(writer, "Simple cycles found: {}", cycles.len())?;
    if cycles.is_empty() {
        writeln!(writer, "Graph is acyclic.")?;
    } else {
        for (idx, cycle) in cycles.iter().enumerate() {
            write!(writer, "Cycle {}:", idx + 1)?;
            let nodes = cycle.nodes();
            if let Some(&first) = nodes.first() {
                for (pos, &node) in nodes.iter().enumerate() {
                    if pos == 0 {
                        write!(writer, " {node}")?;
                    } else {
                        write!(writer, " -> {node}")?;
                    }
                }
                writeln!(writer, " -> {first}")?;
            } else {
                writeln!(writer)?;
            }
        }
    }
    writeln!(writer)?;

    let resolution = resolve_cycles(graph)?;
    let dag = resolution.dag();
    let resolved_graph = dag.graph();
    let removed_edges = resolution.removed_edges();

    let mut original_reachable_pairs: usize = 0;
    let mut resolved_reachable_pairs: usize = 0;
    let mut changed_sources: usize = 0;
    for source in 0..node_count {
        let orig = reachable_from(graph, source)?;
        let res = reachable_from(resolved_graph, source)?;
        original_reachable_pairs += orig.len();
        resolved_reachable_pairs += res.len();
        if orig != res {
            changed_sources += 1;
        }
    }

    writeln!(writer, "CYCLE RESOLUTION")?;
    writeln!(writer, "Policy: DFS back-edge removal")?;
    writeln!(writer, "Removed edges: {}", removed_edges.len())?;
    for edge in removed_edges {
        writeln!(writer, "  {} -> {}", edge.from, edge.to)?;
    }
    writeln!(writer, "Remaining edges: {}", resolved_graph.edge_count())?;
    writeln!(writer, "Resolved graph is acyclic: yes")?;
    writeln!(
        writer,
        "Original reachable pairs: {original_reachable_pairs}"
    )?;
    writeln!(
        writer,
        "Resolved reachable pairs: {resolved_reachable_pairs}"
    )?;
    writeln!(
        writer,
        "Sources with changed reachable sets: {changed_sources}"
    )?;
    writeln!(writer)?;

    writeln!(writer, "REFRESH SCHEDULES")?;
    writeln!(writer, "Schedules are calculated on the resolved DAG.")?;
    for source in 0..node_count {
        if source > 0 {
            writeln!(writer)?;
        }
        let schedule = refresh_schedule(dag, source)?;
        write_schedule(writer, &schedule)?;
    }

    writer.flush()?;
    Ok(())
}

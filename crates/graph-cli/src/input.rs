//! Buffered input parsing and file loading for directed graphs.

use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

use graph_core::{Edge, Graph, GraphError, NodeId};

/// Errors produced while parsing a directed graph from a buffered reader.
#[derive(Debug)]
pub enum ParseError {
    /// An underlying I/O error occurred while reading a physical line.
    Io {
        /// 1-based physical line number being read.
        line: usize,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// The input stream was empty (no header line).
    EmptyInput,
    /// A blank or whitespace-only line was encountered where a header or edge record was expected.
    BlankLine {
        /// 1-based physical line number.
        line: usize,
    },
    /// A header or edge line did not contain the expected number of whitespace-separated tokens.
    InvalidTokenCount {
        /// 1-based physical line number.
        line: usize,
        /// Expected number of tokens (2).
        expected: usize,
        /// Actual number of tokens found.
        actual: usize,
    },
    /// A token was not a valid nonnegative ASCII decimal integer.
    InvalidInteger {
        /// 1-based physical line number.
        line: usize,
        /// Offending token text.
        token: String,
    },
    /// A nonnegative integer token overflowed `usize`.
    IntegerOverflow {
        /// 1-based physical line number.
        line: usize,
        /// Offending token text.
        token: String,
    },
    /// Input ended before all `M` declared edge records were read.
    UnexpectedEof {
        /// 1-based physical line number where EOF was encountered.
        line: usize,
        /// Number of edges declared in the header.
        expected_edges: usize,
        /// Number of edge records actually read before EOF.
        actual_edges: usize,
    },
    /// Non-whitespace content appeared after all `M` declared edge records.
    ExtraRecords {
        /// 1-based physical line number of the first unexpected record.
        line: usize,
        /// Number of edges declared in the header.
        expected_edges: usize,
        /// Edge count at the point the extra record was encountered.
        actual_edges: usize,
    },
    /// An edge endpoint was outside `0..node_count`.
    InvalidEndpoint {
        /// 1-based physical line number of the edge record.
        line: usize,
        /// Out-of-range vertex identifier.
        node: NodeId,
        /// Declared vertex count `N`.
        node_count: usize,
    },
    /// A duplicate directed edge was encountered.
    DuplicateEdge {
        /// 1-based physical line number of the duplicate edge record.
        line: usize,
        /// Duplicated directed edge.
        edge: Edge,
    },
    /// Core graph construction failed (for example, allocation failure or count overflow).
    GraphBuild {
        /// Underlying graph construction error.
        source: GraphError,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { line, source } => {
                write!(f, "I/O error while reading line {line}: {source}")
            }
            Self::EmptyInput => write!(f, "empty input: missing header line"),
            Self::BlankLine { line } => {
                write!(f, "line {line}: unexpected blank line")
            }
            Self::InvalidTokenCount {
                line,
                expected,
                actual,
            } => write!(f, "line {line}: expected {expected} tokens, found {actual}"),
            Self::InvalidInteger { line, token } => write!(
                f,
                "line {line}: invalid nonnegative integer token '{token}'"
            ),
            Self::IntegerOverflow { line, token } => {
                write!(f, "line {line}: integer '{token}' overflows usize")
            }
            Self::UnexpectedEof {
                line,
                expected_edges,
                actual_edges,
            } => write!(
                f,
                "line {line}: unexpected end of input after {actual_edges} of {expected_edges} declared edges"
            ),
            Self::ExtraRecords {
                line,
                expected_edges,
                actual_edges,
            } => write!(
                f,
                "line {line}: unexpected extra record (found at least {actual_edges} edges, header declared {expected_edges})"
            ),
            Self::InvalidEndpoint {
                line,
                node,
                node_count,
            } => write!(
                f,
                "line {line}: invalid node endpoint {node} for graph with {node_count} nodes"
            ),
            Self::DuplicateEdge { line, edge } => write!(
                f,
                "line {line}: duplicate directed edge {} -> {}",
                edge.from, edge.to
            ),
            Self::GraphBuild { source } => write!(f, "failed to construct graph: {source}"),
        }
    }
}

impl Error for ParseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::GraphBuild { source } => Some(source),
            _ => None,
        }
    }
}

/// Errors produced while loading a directed graph from a file path.
#[derive(Debug)]
pub enum LoadError {
    /// Opening the input file failed.
    Io {
        /// Path that failed to open.
        path: PathBuf,
        /// Underlying I/O error.
        source: io::Error,
    },
    /// Parsing the opened file failed.
    Parse {
        /// Path whose contents failed to parse.
        path: PathBuf,
        /// Underlying parse error.
        source: ParseError,
    },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "failed to open '{}': {source}", path.display())
            }
            Self::Parse { path, source } => {
                write!(f, "failed to parse '{}': {source}", path.display())
            }
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source),
        }
    }
}

/// Parses a directed simple graph from a buffered text stream.
///
/// Format:
/// - Line 1: `N M` (two nonnegative ASCII decimal integers).
/// - Next `M` lines: `u v` (two nonnegative ASCII decimal integers in `0..N`).
/// - Leading/trailing whitespace, LF/CRLF line endings, and trailing whitespace-only
///   lines are permitted; interior blank lines, duplicate edges, out-of-range
///   endpoints, and mismatched edge counts are rejected.
///
/// # Errors
/// Returns [`ParseError`] if reading fails, the format or counts are invalid,
/// an endpoint is out of range, a duplicate edge is present, or graph
/// construction fails.
pub fn parse_graph(mut reader: impl BufRead) -> Result<Graph, ParseError> {
    let mut line = String::new();
    let bytes_read = reader
        .read_line(&mut line)
        .map_err(|source| ParseError::Io { line: 1, source })?;
    if bytes_read == 0 {
        return Err(ParseError::EmptyInput);
    }

    let (node_count, edge_count) = parse_pair(&line, 1)?;

    let mut edges = Vec::new();
    for edge_idx in 0..edge_count {
        let line_num = edge_idx.saturating_add(2);
        line.clear();
        let bytes_read = reader
            .read_line(&mut line)
            .map_err(|source| ParseError::Io {
                line: line_num,
                source,
            })?;
        if bytes_read == 0 {
            return Err(ParseError::UnexpectedEof {
                line: line_num,
                expected_edges: edge_count,
                actual_edges: edge_idx,
            });
        }

        let (from, to) = parse_pair(&line, line_num)?;
        if from >= node_count {
            return Err(ParseError::InvalidEndpoint {
                line: line_num,
                node: from,
                node_count,
            });
        }
        if to >= node_count {
            return Err(ParseError::InvalidEndpoint {
                line: line_num,
                node: to,
                node_count,
            });
        }

        edges.try_reserve(1).map_err(|_| ParseError::GraphBuild {
            source: GraphError::AllocationFailed,
        })?;
        edges.push(Edge::new(from, to));
    }

    let mut line_num = edge_count.saturating_add(1);
    loop {
        line_num = line_num.saturating_add(1);
        line.clear();
        let bytes_read = reader
            .read_line(&mut line)
            .map_err(|source| ParseError::Io {
                line: line_num,
                source,
            })?;
        if bytes_read == 0 {
            break;
        }
        if !line.trim().is_empty() {
            return Err(ParseError::ExtraRecords {
                line: line_num,
                expected_edges: edge_count,
                actual_edges: edge_count.saturating_add(1),
            });
        }
    }

    Graph::from_edges(node_count, edges.iter().copied()).map_err(|err| match err {
        GraphError::DuplicateEdge { edge } => {
            let line = edges
                .iter()
                .enumerate()
                .filter(|&(_, &e)| e == edge)
                .nth(1)
                .map_or(2, |(idx, _)| idx.saturating_add(2));
            ParseError::DuplicateEdge { line, edge }
        }
        GraphError::InvalidEndpoint { node, node_count } => {
            let line = edges
                .iter()
                .position(|e| e.from == node || e.to == node)
                .map_or(2, |idx| idx.saturating_add(2));
            ParseError::InvalidEndpoint {
                line,
                node,
                node_count,
            }
        }
        other => ParseError::GraphBuild { source: other },
    })
}

/// Loads and parses a directed simple graph from the file at `path`.
///
/// # Errors
/// Returns [`LoadError::Io`] if the file cannot be opened, or [`LoadError::Parse`]
/// if its contents are invalid.
pub fn load_graph(path: impl AsRef<Path>) -> Result<Graph, LoadError> {
    let path = path.as_ref();
    let file = File::open(path).map_err(|source| LoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let reader = BufReader::new(file);
    parse_graph(reader).map_err(|source| LoadError::Parse {
        path: path.to_path_buf(),
        source,
    })
}

fn parse_pair(line: &str, line_num: usize) -> Result<(usize, usize), ParseError> {
    if line.trim().is_empty() {
        return Err(ParseError::BlankLine { line: line_num });
    }

    let mut tokens = line.split_whitespace();
    let first = match tokens.next() {
        Some(tok) => tok,
        None => return Err(ParseError::BlankLine { line: line_num }),
    };
    let second = match tokens.next() {
        Some(tok) => tok,
        None => {
            return Err(ParseError::InvalidTokenCount {
                line: line_num,
                expected: 2,
                actual: 1,
            });
        }
    };
    if tokens.next().is_some() {
        let actual = 3 + tokens.count();
        return Err(ParseError::InvalidTokenCount {
            line: line_num,
            expected: 2,
            actual,
        });
    }

    let a = parse_ascii_usize(first, line_num)?;
    let b = parse_ascii_usize(second, line_num)?;
    Ok((a, b))
}

fn parse_ascii_usize(token: &str, line_num: usize) -> Result<usize, ParseError> {
    if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError::InvalidInteger {
            line: line_num,
            token: token.to_owned(),
        });
    }

    token
        .parse::<usize>()
        .map_err(|_| ParseError::IntegerOverflow {
            line: line_num,
            token: token.to_owned(),
        })
}

//! CLI input, output, and graph generation helpers for Graphloom.

#![forbid(unsafe_code)]

pub mod input;

pub use graph_algorithms;
pub use graph_core;
pub use input::{LoadError, ParseError, load_graph, parse_graph};

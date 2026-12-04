//! Directed graph analysis algorithms for Graphloom.

#![forbid(unsafe_code)]

pub mod cycles;
pub mod error;
pub mod scc;

pub use cycles::{Cycle, enumerate_cycles, has_cycle};
pub use error::AnalysisError;
pub use graph_core;
pub use scc::strongly_connected_components;

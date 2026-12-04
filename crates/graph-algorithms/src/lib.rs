//! Directed graph analysis algorithms for Graphloom.

#![forbid(unsafe_code)]

pub mod cycles;
pub mod dag;
pub mod error;
pub mod reachability;
pub mod resolution;
pub mod scc;
pub mod scheduling;
pub mod topology;

pub use cycles::{Cycle, enumerate_cycles, has_cycle};
pub use dag::Dag;
pub use error::AnalysisError;
pub use graph_core;
pub use reachability::reachable_from;
pub use resolution::{CycleResolution, resolve_cycles};
pub use scc::strongly_connected_components;
pub use scheduling::{RefreshSchedule, refresh_schedule};
pub use topology::topological_order;

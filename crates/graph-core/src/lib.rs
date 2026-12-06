//! Core directed graph types and traits for Graphloom.

#![forbid(unsafe_code)]

mod error;
mod graph;

pub use error::GraphError;
pub use graph::{Digraph, Edge, Graph, NodeId};

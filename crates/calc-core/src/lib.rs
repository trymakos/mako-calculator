#![forbid(unsafe_code)]

//! Pure calculation domain engine for Mako Calculator (zero UI, zero OS dependencies).

mod engine;

pub use engine::{BinaryOp, CalcEngine, CalcMode, HistoryEntry, ScientificOp};

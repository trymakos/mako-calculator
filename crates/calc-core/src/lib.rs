#![forbid(unsafe_code)]

//! Pure calculation domain engine for Mako Calculator (zero UI, zero OS dependencies).

mod engine;
mod format;
mod scientific;
mod types;

pub use engine::CalcEngine;
pub use format::format_localized;
pub use types::{AngleUnit, BinaryOp, CalcMode, HistoryEntry, ScientificOp};

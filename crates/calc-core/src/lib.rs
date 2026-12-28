#![forbid(unsafe_code)]

//! Pure calculation domain engine for Mako Calculator (zero UI, zero OS dependencies).

mod engine;
mod format;
mod prog_types;
mod programmer;
mod scientific;
mod types;

pub use engine::CalcEngine;
pub use format::{format_expression_localized, format_localized};
pub use prog_types::{CharPreview, CharView, ProgBase, ProgOp, WordSize};
pub use programmer::ProgrammerState;
pub use types::{
    AngleUnit, BinaryOp, CalcMode, HistoryBucket, HistoryEntry, ScientificOp, bucket_for,
    now_unix_seconds,
};

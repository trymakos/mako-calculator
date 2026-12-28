#![forbid(unsafe_code)]

//! Mako Calculator declarative UI library (exposed for headless `mako-test` verification).

mod app;
pub mod i18n;
mod keypad;

pub use app::{CalcMessage, CalculatorApp};

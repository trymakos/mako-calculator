#![forbid(unsafe_code)]

//! Mako Calculator declarative UI library (exposed for headless `mako-test` verification).

mod app;
mod history_ui;
pub mod i18n;
mod keypad;
mod menus;
mod prog_keypad;
mod programmer_ui;
mod sci_keypad;

pub use app::{CalcMessage, CalculatorApp, ProgMsg};

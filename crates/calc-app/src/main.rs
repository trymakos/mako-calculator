#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Mako Calculator executable (`mako-calculator`).

use calc_app::CalculatorApp;
use mako_platform::{RunConfig, run_app};

fn main() {
    if let Err(err) = run_app(CalculatorApp::new(), RunConfig::for_system()) {
        eprintln!("mako-calculator error: {err}");
        std::process::exit(1);
    }
}

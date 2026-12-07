//! Shared guts: paths, config, satiety, ANSI filter, faces, health reports.

pub mod ansi;
pub mod config;
pub mod face;
pub mod fish;
pub mod paths;
pub mod report;
pub mod satiety;

pub use report::{Finding, Report, Severity, Status};

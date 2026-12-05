//! Gage R&R calculator: average-and-range and ANOVA methods.
//!
//! The command line lives in `cli`; the other modules hold the calculation,
//! the input checks, and the text and JSON reports.

pub mod anova;
pub mod avr;
pub mod cli;
pub mod constants;
pub mod csv;
pub mod data;
pub mod fdist;
pub mod json;
pub mod pyfmt;
pub mod report;
pub mod stats;

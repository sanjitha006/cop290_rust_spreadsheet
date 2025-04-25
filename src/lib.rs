// filepath: e:\sem1\cop290_rust_spreadsheet\src\lib.rs

//! # cop290_rust_spreadsheet
//!
//! This crate supports multiple modes:
//! - `moden`: Normal mode
//! - `modee`: Extension mode; run: make ext2
//! - `modev`: Vim mode; run: make ext1

// Always include common module

pub mod spreadsheet;
pub mod expression;
pub mod formula_1;
pub mod depend;
pub mod extn;
pub mod vim;


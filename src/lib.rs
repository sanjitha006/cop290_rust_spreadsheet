// filepath: e:\sem1\cop290_rust_spreadsheet\src\lib.rs

//! # cop290_rust_spreadsheet
//!
//! This crate supports multiple modes:
//! These can be run with the following commands with default rows and columns written in the Makefile. DEFAULT_ARGS = 10 10
//! - `moden`: Normal mode   ; run: `make run`
//! - `modee`: Extension mode; run: `make ext1`
//! - `modev`: Vim mode      ; run: `make ext2`
//!
//! COMMANDS:
//!
//! moden
//! All those supported in the C lab
//!
//! modee
//! `ECSV "out.csv"`
//! `ICSV "./in.csv"` - give path of file
//! `FOR(i,2,3)DO(Ai=Bi+Ci)`
//! `PRINT()` - prints as much as fits the terminal window
//! `PRINT(2,3)` - prints the given range of cells subject to terminal window size and spreadsheet size
//! `HISTO(A1:C7)` - histogram of the given range of cells
//! `check_formula A2 A3` - checks if there is a path from A2 to A3 in the dependency graph
//! `PRINT_DEP(A1)` - prints the cells in the dependency graph of cell A1
//! `PRINT_REVDEP(A1)` - prints the cells in the reverse dependency graph of cell A1
//! `DISP_VAL(A1:A10)` - displays the values of the cells in the given range
//! `DISP_FORM(A1:A10)` - displays the formulas of the cells in the given range
//! `H` - highlights the cells recalculated in the last operation
//!
//! VIM MODE modev
//! Default - enters normal mode
//!
//! ### Normal Mode Keys:
//! - `q` : Quit
//! - `h` / `j` / `k` / `l` : Navigate left / down / up / right
//! - `i` : Enter insert mode
//! - `:` : Enter command mode
//!
//! ### Command Mode Commands:
//! `:A1=B1+C1` , etc. - all those commands supported in the C lab
//! - `:A1` : Go to cell A1
//! - `:y` : Copy current cell, prompts for range of cells to copy
//! - `:w` : Cut current cell, prompts for range of cells to cut
//! - `:p` : Paste to current cell, for the range copied
//! - `:FOR(1,2,3)DO(A1+A2)` : Execute a FOR loop with the given expression
//! - `:POPUP(A1)` : Show a popup displaying the contents of cell A1
//! - `:s/old/new` : Search and replace `old` with `new`
//!
//! - `Esc` : Exit command mode and go to normal mode (without applying the command)
//! - `Enter` : Apply the command and return to normal mode
//!
//! ### Insert Mode Commands:
//! - `Enter` : Apply the value and return to normal mode
//! - `Esc` : Exit insert mode and go to normal mode (without applying the value)
//!
//! ### Core Modules
//! - `depend`: Dependency graph management and recalculation tracking
//! - `expression`: Formula parsing and expression evaluation
//! - `extn`: Extended spreadsheet commands and visualization
//! - `formula_1`: Formula evaluation helpers
//! - `spreadsheet`: Core spreadsheet grid state and cell operations
//! - `vim`: Vim-style modal terminal interface

// Always include common module

/// Dependency graph management and recalculation tracking.
pub mod depend;
/// Formula parsing and expression evaluation.
pub mod expression;
/// Extended spreadsheet commands and visualization.
pub mod extn;
/// Formula evaluation helpers.
pub mod formula_1;
/// Core spreadsheet grid state and cell operations.
pub mod spreadsheet;
/// Vim-style modal terminal interface.
pub mod vim;

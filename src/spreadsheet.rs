//! Spreadsheet data model and utilities.
//!
//! This module provides the core spreadsheet data structures, cell representation,
//! and display/scrolling logic for CLI-based spreadsheet interactions.

use std::collections::{HashMap, HashSet};

/// Converts a column index into a spreadsheet-style base-26 alphabet label (e.g., 1 -> A, 27 -> AA).
///
/// # Example
/// ```
/// assert_eq!(base_26(28), "AB");
/// ```
pub fn base_26(mut x: usize) -> String {
    let mut res = String::new();

    while x > 0 {
        x -= 1;
        res.insert(0, (b'A' + ((x % 26) as u8)) as char);
        x /= 26;
    }
    res.shrink_to_fit();
    res
}

#[cfg(any(feature = "modee", feature = "moden"))]
/// Prints a formatted grid representation of the spreadsheet to the terminal.
pub fn display_spreadsheet(sheet: &Spreadsheet) {
    if !sheet.output_enabled {
        return;
    }

    print!("                ");

    for i in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
        let col_label = base_26(i + 1);
        print!("{:<11}    ", col_label);
    }
    println!();

    for j in sheet.scroll_row..(sheet.scroll_row + 10).min(sheet.rows) {
        print!("{:<11}     ", j + 1);
        for k in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
            if sheet.cells[j][k].is_error {
                print!("ERR            ");
            } else {
                print!("{:<11}    ", sheet.cells[j][k].value);
            }
        }
        println!();
    }
}

#[cfg(any(feature = "modee", feature = "moden"))]
/// Updates the scroll position of the spreadsheet view based on direction.
/// 
/// - `"w"`: scroll up  
/// - `"a"`: scroll left  
/// - `"s"`: scroll down  
/// - `"d"`: scroll right
pub fn handle_scrolling(sheet: &mut Spreadsheet, dir: &str) {
    match dir {
        "w" => sheet.scroll_row = (sheet.scroll_row as isize - 10).max(0) as usize,
        "a" => sheet.scroll_col = (sheet.scroll_col as isize - 10).max(0) as usize,
        "d" => {
            if sheet.scroll_col + 20 > sheet.cols.saturating_sub(1) {
                sheet.scroll_col = (sheet.cols as isize - 10).max(sheet.scroll_col as isize) as usize;
            } else {
                sheet.scroll_col += 10;
            }
        }
        "s" => {
            if sheet.scroll_row + 20 > sheet.rows.saturating_sub(1) {
                sheet.scroll_row = (sheet.rows as isize - 10).max(sheet.scroll_row as isize) as usize;
            } else {
                sheet.scroll_row += 10;
            }
        }
        _ => {}
    }
    if sheet.output_enabled {
        display_spreadsheet(sheet);
    }
}

#[cfg(any(feature = "modee", feature = "moden"))]
/// Disables terminal output for the spreadsheet.
pub fn disable_output(sheet: &mut Spreadsheet) {
    sheet.output_enabled = false;
}

#[cfg(any(feature = "modee", feature = "moden"))]
/// Enables terminal output and triggers a display of the current sheet view.
pub fn enable_output(sheet: &mut Spreadsheet) {
    sheet.output_enabled = true;
    display_spreadsheet(sheet);
}

#[cfg(any(feature = "modee", feature = "moden"))]
/// Scrolls to a specific cell reference (like `"B3"`), updating the sheet view.
///
/// Sets `v` to 0 on invalid input or out-of-bounds coordinates.
pub fn scroll_to(sheet: &mut Spreadsheet, ptr: &str, v: &mut i32) {
    let mut col = 0;
    let mut row = 0;
    let mut is_row = false;

    for c in ptr.chars() {
        if c.is_ascii_alphabetic() && !is_row {
            col = col * 26 + (c as u8 - b'A' + 1) as usize;
        } else if c.is_ascii_digit() {
            is_row = true;
            row = row * 10 + (c as u8 - b'0') as usize;
        } else {
            *v = 0;
            return;
        }
    }

    if row >= 1 && row <= sheet.rows && col >= 1 && col <= sheet.cols {
        sheet.scroll_row = row - 1;
        sheet.scroll_col = col - 1;
        *v = 1;
    } else {
        *v = 0;
    }
}

/// Represents an individual cell in the spreadsheet.
#[derive(Clone)]
pub struct Cell {
    /// Whether the cell contains an error value.
    pub is_error: bool,
    /// The evaluated value of the cell (if not in error).
    pub value: i32,
}

impl Cell {
    /// Creates a new empty cell with default values.
    pub fn new() -> Self {
        Cell {
            is_error: false,
            value: 0,
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new()
    }
}

/// Internal type for representing formula metadata:
/// - function type  
/// - primary operand (row/col)  
/// - secondary operand (row/col)
type FormulaData = (usize, (i32, usize), (i32, usize));

/// Main spreadsheet structure containing cell values, formulas, and dependency tracking.
pub struct Spreadsheet {
    /// Flag for whether terminal output is enabled.
    pub output_enabled: bool,
    /// Starting column of the currently displayed window.
    pub scroll_col: usize,
    /// Starting row of the currently displayed window.
    pub scroll_row: usize,

    /// Number of columns in the spreadsheet.
    pub cols: usize,
    /// Number of rows in the spreadsheet.
    pub rows: usize,
    /// 2D grid of cells in the sheet.
    pub cells: Vec<Vec<Cell>>,
    /// Map of formulas stored in each cell.
    pub formulas: HashMap<(usize, usize), FormulaData>,
    /// Dependency graph: which cells depend on which other cells.
    pub dependencies: HashMap<(usize, usize), HashMap<(usize, usize), ()>>,
    /// Cells marked for recalculation.
    pub recalcs: HashSet<(usize, usize)>,
}

impl Spreadsheet {
    /// Creates a new spreadsheet with the given dimensions.
    ///
    /// # Arguments
    /// - `rows`: number of rows
    /// - `cols`: number of columns
    ///
    /// # Example
    /// ```
    /// let sheet = Spreadsheet::new(20, 10);
    /// assert_eq!(sheet.rows, 20);
    /// ```
    pub fn new(rows: usize, cols: usize) -> Self {
        Spreadsheet {
            output_enabled: true,
            scroll_col: 0,
            scroll_row: 0,
            cols,
            rows,
            cells: vec![vec![Cell::new(); cols]; rows],
            formulas: HashMap::new(),
            dependencies: HashMap::new(),
            recalcs: HashSet::new(),
        }
    }
}

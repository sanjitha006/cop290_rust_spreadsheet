//! Extension utilities for the spreadsheet engine.
//!
//! This module provides support for normal mode's features along with the following:
//! - CSV export/import
//! - Terminal display - adaptive resize to terminal size
//! - Histogram generation
//! - Group assignment of formulas
//! - Formula rendering
//! - Dependency and reverse dependencies printing
//! - Highlighting recently recalculated cells
//! - Displaying values and formulas in a range of cells

#[cfg(feature = "modee")]
use crate::depend::get_adj_list;
#[cfg(feature = "modee")]
use crate::expression::find_row_and_column;
#[cfg(feature = "modee")]
use crate::spreadsheet::base_26;
#[cfg(feature = "modee")]
use crate::spreadsheet::Spreadsheet;
#[cfg(feature = "modee")]
use std::fs::File;
#[cfg(feature = "modee")]
use std::io::{self, BufRead};
#[cfg(feature = "modee")]
use std::io::{BufWriter, Write}; // Changed from depend to crate::depend
                                 // Changed from vim to crate::vim

#[cfg(feature = "modee")]
/// Exports the spreadsheet contents to a CSV file.
///
/// # Arguments
/// * `filename` - The name of the file to write to.
/// * `sheet` - A reference to the spreadsheet to export.
///
/// # Returns
/// An `io::Result<()>` indicating success or failure.
pub fn export_to_csv(filename: &str, sheet: &Spreadsheet) -> std::io::Result<()> {
    let file = File::create(filename)?;
    let mut writer = BufWriter::new(file);

    for row in 0..sheet.rows {
        let mut line: Vec<String> = Vec::new();

        for col in 0..sheet.cols {
            let cell = &sheet.cells[row][col];
            line.push(cell.value.to_string()); // or whatever field you want to export
        }

        writeln!(writer, "{}", line.join(","))?;
    }

    println!("Spreadsheet exported successfully to {}", filename);
    Ok(())
}
#[cfg(feature = "modee")]
/// Initializes the spreadsheet from a CSV file.
///
/// Reads values line by line and populates the sheet's cells.
///
/// # Arguments
/// * `filename` - The CSV file path to load.
/// * `sheet` - The spreadsheet to modify.
pub fn init_from_csv(filename: &str, sheet: &mut Spreadsheet) {
    let file = File::open(filename).expect("Unable to open file");
    let reader = io::BufReader::new(file);

    let mut row: usize = 0;
    for l in reader.lines() {
        let line = l.expect("Unable to read");

        let values: Vec<&str> = line.split(',').collect();
        for (col, value) in values.iter().enumerate() {
            if col < sheet.cols && row < sheet.rows {
                sheet.cells[row][col].value = value.parse::<i32>().unwrap_or_default();
            }
        }

        row += 1;
        if row >= sheet.rows {
            break;
        }
    }
}
#[cfg(feature = "modee")]
/// Assigns a formula to multiple cells in a looped fashion by substituting a variable.
///
/// # Arguments
/// * `formula` - The formula string containing a loop variable.
/// * `var` - The loop variable to replace.
/// * `start` - The starting index of the loop.
/// * `stop` - The ending index of the loop.
/// * `sheet` - The spreadsheet to modify.
/// * `v` - A mutable flag set to 0 on failure.
pub fn group_assign(
    formula: &str,
    var: &str,
    start: usize,
    stop: usize,
    sheet: &mut Spreadsheet,
    v: &mut i32,
) {
    if stop > sheet.rows || start > sheet.rows || start > stop {
        *v = 0;
        return;
    }
    for n in start..(stop + 1) {
        // Replace all instances of the loop variable with the current number
        let replaced_formula = formula.replace(var, &n.to_string());
        find_row_and_column(sheet, replaced_formula.as_str(), v);
        if *v == 0 {
            return;
        }
    }
    *v = 1;
}

/// obtain terminal size at the time of parsing input
#[cfg(feature = "modee")]
fn get_terminal_size() -> (usize, usize) {
    if let Some((width, height)) = term_size::dimensions() {
        (width, height)
    } else {
        (80, 24) // fallback
    }
}
#[cfg(feature = "modee")]
/// Displays a portion of the spreadsheet in the terminal based on terminal size.
///
/// # Arguments
/// * `sheet` - The spreadsheet to display.
/// * `r` - Maximum row to display.
/// * `c` - Maximum column to display.
pub fn display_term(sheet: &Spreadsheet, r: usize, c: usize) {
    let (mut max_term_c, mut max_term_r) = get_terminal_size();
    max_term_c /= 15;
    max_term_r /= 4;
    if !sheet.output_enabled {
        return;
    }

    print!("                ");

    for i in sheet.scroll_col..(sheet.scroll_col + max_term_c).min(sheet.cols).min(c) {
        let col_label = base_26(i + 1);
        print!("{:<11}    ", col_label);
    }
    println!("\n");

    for j in sheet.scroll_row..(sheet.scroll_row + max_term_r).min(sheet.rows).min(r) {
        print!("{:<11}     ", j + 1);
        for k in sheet.scroll_col..(sheet.scroll_col + max_term_c).min(sheet.cols).min(c) {
            if sheet.cells[j][k].is_error {
                print!("ERR            ");
            } else {
                print!("{:<11}    ", sheet.cells[j][k].value);
            }
        }
        println!("\n");
    }
}

#[cfg(feature = "modee")]
use crossterm::terminal::size;

#[cfg(feature = "modee")]
/// Renders a histogram for a range of cell values in the terminal.
///
/// # Arguments
/// * `sheet` - The spreadsheet containing the data.
/// * `r1`, `c1`, `r2`, `c2` - Coordinates defining the range.
/// * `v` - A mutable flag set to 0 on failure.
pub fn display_histo(sheet: &Spreadsheet, r1: usize, c1: usize, r2: usize, c2: usize, v: &mut i32) {
    if r1 > r2 || c1 > c2 || r1 < 1 || c1 < 1 || r2 > sheet.rows || c2 > sheet.cols {
        *v = 0;
        return;
    }

    let mut cells_with_values = Vec::new();

    for row in r1.min(r2)..=r1.max(r2) {
        for col in c1.min(c2)..=c1.max(c2) {
            let cell = &sheet.cells[row - 1][col - 1];
            // If cell.value is i32:
            let num = cell.value as f64;
            let cell_name = format!("{}{}", base_26(col), row);
            cells_with_values.push((cell_name, num));
        }
    }

    let max_value = cells_with_values
        .iter()
        .map(|(_, val)| *val)
        .fold(f64::MIN, f64::max);

    let (term_width, _) = size().unwrap_or((80, 24));
    let max_bar_width = term_width.saturating_sub(18) as usize; // leave space for labels

    for (cell_name, val) in cells_with_values {
        let bar_len = if max_value == 0.0 {
            0
        } else {
            ((val / max_value) * max_bar_width as f64).round() as usize
        };

        let bar = "▇".repeat(bar_len);
        println!(
            "{:<6} | {:<width$} ({:.2})",
            cell_name,
            bar,
            val,
            width = max_bar_width
        );
    }
}
#[cfg(feature = "modee")]
/// Prints reverse dependencies (cells that depend on the given cell).
///
/// # Arguments
/// * `sheet` - The spreadsheet to inspect.
/// * `r`, `c` - The cell coordinates.
pub fn print_revdep(sheet: &Spreadsheet, r: usize, c: usize) {
    if r > sheet.rows || c > sheet.cols {
        println!("Invalid cell reference.");
        return;
    }

    //let cell = &sheet.cells[r - 1][c - 1];
    println!("Dependencies for cell {}{}:", base_26(c), r);
    if let Some(dep_map) = sheet.dependencies.get(&(r - 1, c - 1)) {
        for &(dep_r, dep_c) in dep_map.keys() {
            // println!("{} {}",dep_c,dep_r);
            println!("{}{}", base_26(dep_c + 1), dep_r + 1);
        }
    } else {
        println!("No dependencies found.");
    }
}

#[cfg(feature = "modee")]
/// Generates a readable formula string for a given formula representation.
///
/// # Arguments
/// * `r`, `c` - The coordinates of the cell.
/// * `formula` - The internal formula representation.
/// # Returns
/// * a string representing the formula ex. "A1=B1+3"
pub fn formula_gen(r: usize, c: usize, formula: (usize, (i32, usize), (i32, usize))) -> String {
    let (symbol, (b, col1), (d, col2)) = formula;

    //let _cell = format!("{}{}", base_26(c), r + 1); // just to note where this formula lives if needed

    match symbol {
        1 => format!("{}{} = CELL({}{})", base_26(c), r, base_26(col1 + 1), b + 1),
        2 => format!("{}{} = {}", base_26(c), r, b),
        3 => format!(
            "{}{} = MIN({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        4 => format!(
            "{}{} = MAX({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        5 => format!(
            "{}{} = SUM({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        6 => format!(
            "{}{} = AVG({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        7 => format!(
            "{}{} = STDEV({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        8 => {
            if d >= 0 {
                // Direct value case: SLEEP(value, return_value)
                format!("{}{} = SLEEP({})", base_26(c), r, d)
            } else {
                // Cell reference case: SLEEP(cell_reference, return_value)
                format!(
                    "{}{} = SLEEP({}{})",
                    base_26(c),
                    r,
                    base_26(col1 + 1),
                    (b + 1)
                )
            }
        }
        9 => format!("{}{} = {}+{}", base_26(c), r, b, d),
        10 => format!("{}{} = {}+{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        11 => format!("{}{} = {}{}+{}", base_26(c), r, base_26(col1 + 1), b + 1, d),
        12 => format!(
            "{}{} = {}{}+{}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        13 => format!("{}{} = {}-{}", base_26(c), r, b, d),
        14 => format!("{}{} = {}-{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        15 => format!("{}{} = {}{}-{}", base_26(c), r, base_26(col1 + 1), b + 1, d),
        16 => format!(
            "{}{} = {}{}-{}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        17 => format!("{}{} = {}*{}", base_26(c), r, b, d),
        18 => format!("{}{} = {}*{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        19 => format!("{}{} = {}{}*{}", base_26(c), r, base_26(col1 + 1), b + 1, d),
        20 => format!(
            "{}{} = {}{}*{}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        21 => format!("{}{} = {}/{}", base_26(c), r, b, d),
        22 => format!("{}{} = {}/{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        23 => format!(
            "{}{} = {}{} / {}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            d
        ),
        24 => format!(
            "{}{} = {}{} / {}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1 + 1),
            d + 1
        ),
        _ => format!("{}{} = UNKNOWN", base_26(c), r),
    }
}
#[cfg(feature = "modee")]
/// Prints the direct dependencies of a given cell.
///
/// # Arguments
/// * `sheet` - The spreadsheet to inspect.
/// * `r`, `c` - The cell coordinates.
pub fn print_dep(sheet: &Spreadsheet, r: usize, c: usize) {
    if r > sheet.rows || c > sheet.cols {
        println!("Invalid cell reference.");
        return;
    }

    println!("Dependencies for cell {}{}:", base_26(c), r);
    let adj_list = get_adj_list(sheet, r - 1, c - 1); // Added missing semicolon
    if !adj_list.is_empty() {
        for &(r1, c1) in &adj_list {
            println!("{}{}", base_26(c1 + 1), r1 + 1);
        }
    } else {
        println!("No dependencies found.");
    }
}

#[cfg(feature = "modee")]
/// Displays values in a specified cell range.
///
/// # Arguments
/// * `sheet` - The spreadsheet to read from.
/// * `r1`, `c1`, `r2`, `c2` - Cell range bounds.
/// * `v` - A mutable flag set to 0 on failure.
pub fn disp_val_range(
    sheet: &Spreadsheet,
    r1: usize,
    c1: usize,
    r2: usize,
    c2: usize,
    v: &mut i32,
) {
    // println!("{}",3);
    if r1 > r2 || c1 > c2 || r1 < 1 || c1 < 1 || r2 > sheet.rows || c2 > sheet.cols {
        *v = 0;
        return;
    }

    for row in r1..=r2 {
        for col in c1..=c2 {
            let cell = &sheet.cells[row - 1][col - 1];
            if cell.is_error {
                print!("ERR ");
            } else {
                print!("{} ", cell.value);
            }
        }
        println!();
    }
}

#[cfg(feature = "modee")]
/// Displays formulas in a specified cell range.
///
/// # Arguments
/// * `sheet` - The spreadsheet to read from.
/// * `r1`, `c1`, `r2`, `c2` - Cell range bounds.
/// * `v` - A mutable flag set to 0 on failure.
pub fn disp_formula_range(
    sheet: &Spreadsheet,
    r1: usize,
    c1: usize,
    r2: usize,
    c2: usize,
    v: &mut i32,
) {
    if r1 > r2 || c1 > c2 || r1 < 1 || c1 < 1 || r2 > sheet.rows || c2 > sheet.cols {
        *v = 0;
        return;
    }

    for row in r1.min(r2)..=r1.max(r2) {
        for col in c1.min(c2)..=c1.max(c2) {
            match sheet.formulas.get(&(row - 1, col - 1)) {
                Some(formula_data) => {
                    let formula_string = formula_gen(row, col, *formula_data); // Changed from formulae_gen to formula_gen
                    print!("{} ", formula_string);
                }
                None => print!("No formula found. "),
            }
        }
        println!();
    }
}
#[cfg(feature = "modee")]
use crossterm::style::Stylize;

#[cfg(feature = "modee")]
/// Highlights recently recalculated cells in the terminal display.
///
/// Uses color coding to indicate errors and valid results.
pub fn highlight(sheet: &Spreadsheet) {
    let highlight = &sheet.recalcs;

    if !sheet.output_enabled {
        return;
    }

    print!("             ");

    for i in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
        let col_label = base_26(i + 1);
        print!("{:<11} ", col_label);
    }
    println!();

    for j in sheet.scroll_row..(sheet.scroll_row + 10).min(sheet.rows) {
        print!("{:<11} ", j + 1);
        for k in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
            if highlight.contains(&(j, k)) {
                if sheet.cells[j][k].is_error {
                    print!("{:<11} ", format!("{:<11}", "ERR").on_red());
                } else {
                    print!(
                        "{:<11} ",
                        format!("{:<11}", sheet.cells[j][k].value).on_green()
                    );
                }
            } else if sheet.cells[j][k].is_error {
                print!("ERR            ");
            } else {
                print!("{:<11} ", sheet.cells[j][k].value);
            }
        }
    }

    println!();
}

use std::collections::{HashMap,HashSet};

pub fn base_26(mut x: usize) -> String {
    let mut res = String::new();

    while x > 0 {
        x -= 1;
        res.insert(0, (b'A' + ((x % 26) as u8)) as char);
        x /= 26;
    }
    res.shrink_to_fit(); // Optimize String capacity
    res
}

#[cfg(any(feature = "modee", feature = "moden"))]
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
pub fn handle_scrolling(sheet: &mut Spreadsheet, dir: &str) {
    match dir {
        "w" => sheet.scroll_row = (sheet.scroll_row as isize - 10).max(0) as usize,
        "a" => sheet.scroll_col = (sheet.scroll_col as isize - 10).max(0) as usize,
        "d" => {
            if sheet.scroll_col + 20 > (sheet.cols.saturating_sub(1)) {
                sheet.scroll_col =
                    (sheet.cols as isize - 10).max(sheet.scroll_col as isize) as usize;
            } else {
                sheet.scroll_col += 10;
            }
        }
        "s" => {
            if sheet.scroll_row + 20 > (sheet.rows.saturating_sub(1)) {
                sheet.scroll_row =
                    (sheet.rows as isize - 10).max(sheet.scroll_row as isize) as usize;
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
pub fn disable_output(sheet: &mut Spreadsheet) {
    sheet.output_enabled = false;
}

#[cfg(any(feature = "modee", feature = "moden"))]
pub fn enable_output(sheet: &mut Spreadsheet) {
    sheet.output_enabled = true;
    display_spreadsheet(sheet);
}

#[cfg(any(feature = "modee", feature = "moden"))]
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
            return; // Invalid input
        }
    }

    if row >= 1 && row <= sheet.rows && col >= 1 && col <= sheet.cols {
        sheet.scroll_row = row - 1;
        sheet.scroll_col = col - 1;
        *v = 1;
    } else {
        *v = 0;
        // return; // Out of sheet bounds
    }
}

#[derive(Clone)]
pub struct Cell {
    pub is_error: bool,
    pub value: i32,
}

impl Cell {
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



type FormulaData = (usize, (i32, usize), (i32, usize));

// pub formulas: HashMap<(usize, usize), FormulaData>;
pub struct Spreadsheet {
    pub output_enabled: bool,
    pub scroll_col: usize,
    pub scroll_row: usize,

    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Vec<Cell>>,
    pub formulas: HashMap<(usize, usize), FormulaData>,
    pub dependencies: HashMap<(usize, usize), HashMap<(usize, usize), ()>>,
    pub recalcs: HashSet<(usize, usize)>,
}

impl Spreadsheet {
    pub fn new(rows: usize, cols: usize) -> Self {
        // Estimate initial capacities based on sheet size
        // let estimated_formulas = (rows * cols) / 10; // Assume 10% of cells have formulas
        let formulas = HashMap::new();
        // with_capacity(estimated_formulas);

        // let estimated_deps = estimated_formulas * 2; // Average 2 dependencies per formula
        let dependencies = HashMap::new();
        // with_capacity(estimated_deps);

        Spreadsheet {
            output_enabled: true,
            scroll_col: 0,
            scroll_row: 0,
            cols,
            rows,
            cells: vec![vec![Cell::new(); cols]; rows],
            formulas,
            dependencies,
            recalcs: HashSet::new(),
        }
    }
}

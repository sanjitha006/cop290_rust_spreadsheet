//! This module does the input parsing and handles calling appropriate functions for formula assignment.
use crate::formula_1::*;
use crate::spreadsheet::Spreadsheet;

/// Finds the row and column indices (1-based) from the string representation of a cell reference (e.g., `"A1"`, `"Z10"`, `"AB12"`).
///
/// # Arguments
/// - `i`: Starting index in the input string from where to parse the cell reference  
/// - `input`: The input string containing the cell reference  
/// - `rows`: Maximum allowed number of rows in the spreadsheet  
/// - `cols`: Maximum allowed number of columns in the spreadsheet  
///
/// # Returns
/// - `Some((row, col, next_index))` — the parsed row, column, and index immediately after the cell reference if valid  
/// - `None` — if the reference is invalid or out of range  
///
/// # Example
///
/// let result = find_r_c(0, "B12+C9", 999, 18278);
/// assert_eq!(result, Some((12, 2, 3))); // Row 12, Column 2, next parsing index is 3
///
pub fn find_r_c(i: usize, input: &str, rows: usize, cols: usize) -> Option<(usize, usize, usize)> {
    let mut r: usize = 0;
    let mut c: usize = 0;
    let mut chars: Vec<char> = input.chars().collect();
    chars.shrink_to_fit(); // Add this line to optimize memory usage
    let mut idx: usize = i;
    // Parse the uppercase letter part for 'r'
    while idx < chars.len() && chars[idx].is_ascii_uppercase() {
        c = c * 26 + ((chars[idx] as usize) - ('A' as usize) + 1);
        idx += 1;
    }
    if c == 0 || c > cols {
        return None;
    }

    while idx < chars.len() && chars[idx].is_ascii_digit() {
        r = r * 10 + ((chars[idx] as usize) - ('0' as usize));
        idx += 1;
    }

    if r == 0 || r > rows {
        return None;
    }

    Some((r, c, idx))
}

/// Extracts an integer value from the input string starting at the given index.
///
/// Used for parsing numbers in formula assignments.
///
/// # Arguments
/// - `i`: The starting index in the input string  
/// - `input`: The string containing the number
///
/// # Returns
/// - `Some((value, next_index))` where `value` is the parsed integer and `next_index` is the index after the number  
/// - Always returns `Some`, even if no digits are found (value will be `0` and `next_index == i`)
///
/// # Example
///
/// let result = find_val(0, "123+A1");
/// returns Some(123, 3);
///
pub fn find_val(i: usize, input: &str) -> Option<(i32, usize)> {
    let mut val: i32 = 0;
    let chars: Vec<char> = input.chars().collect();
    let mut idx = i;

    // Parse the digit part for 'val'
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        val = val * 10 + ((chars[idx] as i32) - ('0' as i32));
        idx += 1;
    }

    Some((val, idx))
}

/// Checks if the given row and column indices are within the bounds of the spreadsheet.
/// # Arguments
/// * `spreadsheet`: reference to the spreadsheet
/// * `i`: row index (1-based)
/// * `j`: column index (1-based)
/// # Returns
/// * `true` if the indices are valid, `false` otherwise
pub fn check(spreadsheet: &Spreadsheet, i: usize, j: usize) -> bool {
    if i < 1 || i > spreadsheet.rows || j < 1 || j > spreadsheet.cols {
        return false;
    }
    true
}

/// Parses the left-hand side (LHS) of a formula assignment to determine the target cell's row and column.
///
/// # Arguments
/// - `spreadsheet`: Mutable reference to the spreadsheet  
/// - `input`: The full input string containing the formula assignment  
/// - `v`: A mutable flag used to track validity (set to `0` on failure)  
///
/// # Behavior
/// - If the cell reference or syntax is invalid, sets `*v = 0` and returns early  
/// - If valid, calls `call_by_formulae()` with the RHS expression for evaluation  
///
/// # Example
///
/// let mut v = 1;
/// find_row_and_column(&mut spreadsheet, "B2=A1+C3", &mut v);
/// // If "B2" is a valid cell and the formula is valid, `v` remains 1 and calls call_by_formula with "A1+C3"
///
pub fn find_row_and_column(spreadsheet: &mut Spreadsheet, input: &str, v: &mut i32) {
    let l = input.len();
    let mut i: usize = 0;
    let r_max: usize = spreadsheet.rows;
    let c_max: usize = spreadsheet.cols;
    let (r, c, new_i) = match find_r_c(i, input, r_max, c_max) {
        Some(tuple) => tuple,
        None => {
            *v = 0;
            return;
        }
    };
    i = new_i;
    if input.chars().nth(i) != Some('=') {
        *v = 0;
        return;
    }
    i += 1;
    let mut recalc = 0;
    if !check(spreadsheet, r, c) {
        *v = 0;
        return;
    }

    if i == l {
        *v = 0;
        return;
    }
    if *v == 0 {
        return;
    }
    call_by_formulae(spreadsheet, &input[i..], v, &mut recalc, &r, &c);
}

/// Calls appropriate arithmetic or range functions by parsing RHS of the formula assignment
/// # Arguments
/// * `spreadsheet`: mutable reference to the spreadsheet
/// * `input`: string input representing the RHS of the formula
/// * `v`: mutable reference to integer to indicate validity of command - 0 if unrecognised command
/// * `recalc`: Set to `1` to indicate recalculation mode (operation functions skip dependency checks)  
/// * `r,c`: row and column index of the cell to be assigned the formula
/// # Returns
/// * None
/// # Operation
/// * Parses the input string to identify the type of formula (arithmetic or range function) EX: if input = "A1+B1" then calls additionwithcells
pub fn call_by_formulae(
    spreadsheet: &mut Spreadsheet,
    input: &str,
    v: &mut i32,
    recalc: &mut i32,
    r: &usize,
    c: &usize,
) {
    let l = input.len();
    let r_max = spreadsheet.rows;
    let c_max = spreadsheet.cols;
    let chars: Vec<char> = input.chars().collect();
    let mut i: usize = 0;
    let mut val1: i32;
    let mut r1: usize;
    let mut c1: usize;
    let mut r2: usize;
    let mut c2: usize;

    let j: usize = i;
    if i < l && chars[i].is_ascii_uppercase() {
        let mut flag = 0; //if min max...flag=1... none case will be matched
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                flag = 1;
                (0, 0, 0)
            }
        };
        if flag == 0 {
            r1 = nr1;
            c1 = nc1;
            i = new_i;
            if i == l {
                if !check(spreadsheet, r1, c1) {
                    *v = 0;
                    return;
                }
                assigncell(spreadsheet, (*r - 1, *c - 1), (r1 - 1, c1 - 1), v, recalc);
                if *v == 0 {
                    return;
                }
                spreadsheet
                    .formulas
                    .insert((*r - 1, *c - 1), (1, ((r1 - 1) as i32, c1 - 1), (0, 0)));
                //TC OF THIS INSERT
                *v = 1;
                return;
            }
        }
    } else {
        let mut neg: i32 = 1;
        if i < l && chars[i] == '-' {
            neg = -1;
            i += 1;
        }
        if i == l {
            *v = 0;
            return;
        }
        let mut flag = 0;
        let (val, new_i) = match find_val(i, input) {
            Some(tuple) => tuple,
            None => {
                flag = 1;
                (0, 0)
            }
        };
        if flag == 0 {
            val1 = val;
            i = new_i;
            if i == l {
                // if !check(spreadsheet, *r, *c) {
                //     *v = 0;
                //     return;
                // }//changed
                assignvalue(spreadsheet, (*r - 1, *c - 1), neg * val1, v, recalc);
                if *v == 0 {
                    return;
                }
                // spreadsheet
                //     .formulas
                //     .insert((*r - 1, *c - 1), (2, (neg * val1, 0), (0, 0)));
                *v = 1;
                return;
            }
        }
    }
    i = j;
    r1 = 0;
    c1 = 0;
    r2 = 0;
    c2 = 0;
    val1 = -1;

    if i + 4 <= l && &input[i..i + 4] == "MIN(" {
        i += 4;
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r1 = nr1;
        c1 = nc1;
        i = new_i;
        if i < l && input.chars().nth(i) != Some(':') {
            *v = 0;
            return;
        }
        i += 1;
        let (nr2, nc2, new_i2) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r2 = nr2;
        c2 = nc2;
        i = new_i2;
        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r1, c1) {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r2, c2) {
            *v = 0;
            return;
        }
        minimum(
            spreadsheet,
            (*r - 1, *c - 1),
            (r1 - 1, c1 - 1),
            (r2 - 1, c2 - 1),
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
        spreadsheet.formulas.insert(
            (*r - 1, *c - 1),
            (3, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
        );
        *v = 1;
        return;
    } else if i + 4 <= l && &input[i..i + 4] == "MAX(" {
        i += 4;
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r1 = nr1;
        c1 = nc1;
        i = new_i;
        if i < l && input.chars().nth(i) != Some(':') {
            *v = 0;
            return;
        }
        i += 1;
        let (nr2, nc2, new_i2) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r2 = nr2;
        c2 = nc2;
        i = new_i2;
        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r1, c1) {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r2, c2) {
            *v = 0;
            return;
        }
        maximum(
            spreadsheet,
            (*r - 1, *c - 1),
            (r1 - 1, c1 - 1),
            (r2 - 1, c2 - 1),
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
        spreadsheet.formulas.insert(
            (*r - 1, *c - 1),
            (4, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
        );
        *v = 1;
        return;
    } else if i + 4 <= l && &input[i..i + 4] == "SUM(" {
        i += 4;
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r1 = nr1;
        c1 = nc1;
        i = new_i;
        if i < l && input.chars().nth(i) != Some(':') {
            *v = 0;
            return;
        }
        i += 1;
        let (nr2, nc2, new_i2) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r2 = nr2;
        c2 = nc2;
        i = new_i2;
        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r1, c1) {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r2, c2) {
            *v = 0;
            return;
        }
        summation(
            spreadsheet,
            (*r - 1, *c - 1),
            (r1 - 1, c1 - 1),
            (r2 - 1, c2 - 1),
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
        spreadsheet.formulas.insert(
            (*r - 1, *c - 1),
            (5, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
        );
        *v = 1;
        return;
    } else if i + 4 <= l && &input[i..i + 4] == "AVG(" {
        i += 4;
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r1 = nr1;
        c1 = nc1;
        i = new_i;
        if i < l && input.chars().nth(i) != Some(':') {
            *v = 0;
            return;
        }
        i += 1;
        let (nr2, nc2, new_i2) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r2 = nr2;
        c2 = nc2;
        i = new_i2;
        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r1, c1) {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r2, c2) {
            *v = 0;
            return;
        }
        average(
            spreadsheet,
            (*r - 1, *c - 1),
            (r1 - 1, c1 - 1),
            (r2 - 1, c2 - 1),
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
        spreadsheet.formulas.insert(
            (*r - 1, *c - 1),
            (6, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
        );
        *v = 1;
        return;
    } else if i + 6 <= l && &input[i..i + 6] == "STDEV(" {
        i += 6;
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r1 = nr1;
        c1 = nc1;
        i = new_i;
        if i < l && input.chars().nth(i) != Some(':') {
            *v = 0;
            return;
        }
        i += 1;
        let (nr2, nc2, new_i2) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                *v = 0;
                return;
            }
        };
        r2 = nr2;
        c2 = nc2;
        i = new_i2;
        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r1, c1) {
            *v = 0;
            return;
        }
        if !check(spreadsheet, r2, c2) {
            *v = 0;
            return;
        }
        stdev(
            spreadsheet,
            (*r - 1, *c - 1),
            (r1 - 1, c1 - 1),
            (r2 - 1, c2 - 1),
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
        spreadsheet.formulas.insert(
            (*r - 1, *c - 1),
            (7, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
        );
        *v = 1;
        return;
    } else if i + 6 <= l && &input[i..i + 6] == "SLEEP(" {
        i += 6;
        let mut flag = 0;
        let (nr1, nc1, new_i) = match find_r_c(i, input, r_max, c_max) {
            Some(tuple) => tuple,
            None => {
                flag = 1;
                (0, 0, 0)
            }
        };
        if flag == 0 {
            r1 = nr1;
            c1 = nc1;
            i = new_i;
            val1 = -1; 
            if !check(spreadsheet, r1, c1) {
                *v = 0;
                return;
            }
        }

        if flag == 1 {
            let (val, new_i) = match find_val(i, input) {
                Some(tuple) => tuple,
                None => {
                    *v = 0;
                    return;
                }
            };
            val1 = val;
            if i==new_i {
                *v = 0;
                return;
            }
            i = new_i;
            r1 = 1;
            c1 = 1;
        }

        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }

        sleep_cell(
            spreadsheet,
            (*r - 1, *c - 1),
            (r1 - 1, c1 - 1),
            val1,
            v,
            recalc,
        );

        if *v == 0 {
            return;
        }
        
        spreadsheet
            .formulas
            .insert((*r - 1, *c - 1), (8, ((r1 - 1) as i32, c1 - 1), (val1, 0)));
        *v = 1;
        return;
    } else {
        while i < l && chars[i].is_ascii_uppercase() {
            c1 = c1 * 26 + (chars[i] as usize - 'A' as usize) + 1;
            i += 1;
        }
        let mut neg1: i32 = 1;
        if i < l && chars[i] == '-' {
            neg1 = -1;
            i += 1;
        }
        let c1check = i;
        while i < l && chars[i].is_ascii_digit() {
            r1 = r1 * 10 + (chars[i] as usize - '0' as usize);
            i += 1;
        }
        if i - c1check == 0 {
            *v = 0;
            return;
        }
        if c1 != 0 && (!check(spreadsheet, r1, c1)||neg1==-1) {
            *v = 0;
            return;
        }

        if i == l {
            *v = 0;
            return;
        }
        if chars[i] != '*' && chars[i] != '+' && chars[i] != '-' && chars[i] != '/' {
            *v = 0;
            return;
        }
        let sign = chars[i];
        i += 1;
        while i < l && chars[i].is_ascii_uppercase() {
            c2 = c2 * 26 + ((chars[i] as usize) - ('A' as usize)) + 1;
            i += 1;
        }
        let mut neg2: i32 = 1;
        if i < l && chars[i] == '-' {
            neg2 = -1;
            i += 1;
        }
        let c2check = i;
        while i < l && chars[i].is_ascii_digit() {
            r2 = r2 * 10 + ((chars[i] as usize) - ('0' as usize));
            i += 1;
        }
        if i - c2check == 0 {
            *v = 0;
            return;
        }
        if c2 != 0 && (!check(spreadsheet, r2, c2) || neg2 == -1) {
            *v = 0;
            return;
        }

        if i != l {
            *v = 0;
            return;
        }
        if sign == '+' {
            if c1 == 0 {
                if c2 == 0 {
                    additionwithvalues(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (9, (neg1 * r1 as i32, 0), (neg2 * r2 as i32, 0)),
                    );
                    *v = 1;
                    return;
                } else {
                    additionofvalueandcell(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        (r2 - 1, c2 - 1),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (10, (neg1 * r1 as i32, 0), ((r2 - 1) as i32, c2 - 1)),
                    );
                    *v = 1;
                    return;
                }
            } else if c2 == 0 {
                additionofcellandvalue(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    neg2 * (r2 as i32),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (11, ((r1 - 1) as i32, c1 - 1), (neg2 * r2 as i32, 0)),
                );
                *v = 1;
                return;
            } else {
                additionwithcells(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    (r2 - 1, c2 - 1),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (12, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
                );
                *v = 1;
                return;
            }
        }
        if sign == '-' {
            if c1 == 0 {
                if c2 == 0 {
                    subtractionwithvalues(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (13, (neg1 * r1 as i32, 0), (neg2 * r2 as i32, 0)),
                    );
                    *v = 1;
                    return;
                } else {
                    subtractionofvalueandcell(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        (r2 - 1, c2 - 1),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (14, (neg1 * r1 as i32, 0), ((r2 - 1) as i32, c2 - 1)),
                    );
                    *v = 1;
                    return;
                }
            } else if c2 == 0 {
                subtractionofcellandvalue(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    neg2 * (r2 as i32),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (15, ((r1 - 1) as i32, c1 - 1), (neg2 * r2 as i32, 0)),
                );
                *v = 1;
                return;
            } else {
                subtractionwithcells(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    (r2 - 1, c2 - 1),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (16, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
                );
                *v = 1;
                return;
            }
        }
        if sign == '*' {
            if c1 == 0 {
                if c2 == 0 {
                    multiplicationwithvalues(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (17, (neg1 * r1 as i32, 0), (neg2 * r2 as i32, 0)),
                    );
                    *v = 1;
                    return;
                } else {
                    multiplicationofvalueandcell(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        (r2 - 1, c2 - 1),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (18, (neg1 * r1 as i32, 0), ((r2 - 1) as i32, c2 - 1)),
                    );
                    *v = 1;
                    return;
                }
            } else if c2 == 0 {
                multiplicationofcellandvalue(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    neg2 * (r2 as i32),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (19, ((r1 - 1) as i32, c1 - 1), (neg2 * r2 as i32, 0)),
                );
                *v = 1;
                return;
            } else {
                multiplicationwithcells(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    (r2 - 1, c2 - 1),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (20, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
                );
                *v = 1;
                return;
            }
        }
        if sign == '/' {
            if c1 == 0 {
                if c2 == 0 {
                    divisionwithvalues(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (21, (neg1 * r1 as i32, 0), (neg2 * r2 as i32, 0)),
                    );
                    *v = 1;
                    return;
                } else {
                    divisionofvalueandcell(
                        spreadsheet,
                        (*r - 1, *c - 1),
                        neg1 * (r1 as i32),
                        (r2 - 1, c2 - 1),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    spreadsheet.formulas.insert(
                        (*r - 1, *c - 1),
                        (22, (neg1 * r1 as i32, 0), ((r2 - 1) as i32, c2 - 1)),
                    );
                    *v = 1;
                    return;
                }
            } else if c2 == 0 {
                divisionofcellandvalue(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    neg2 * (r2 as i32),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (23, ((r1 - 1) as i32, c1 - 1), (neg2 * r2 as i32, 0)),
                );
                *v = 1;
                return;
            } else {
                divisionwithcells(
                    spreadsheet,
                    (*r - 1, *c - 1),
                    (r1 - 1, c1 - 1),
                    (r2 - 1, c2 - 1),
                    v,
                    recalc,
                );
                if *v == 0 {
                    return;
                }
                spreadsheet.formulas.insert(
                    (*r - 1, *c - 1),
                    (24, ((r1 - 1) as i32, c1 - 1), ((r2 - 1) as i32, c2 - 1)),
                );
                *v = 1;
                return;
            }
        }
    }
    *v = 0;
}

/// Calculates the value of a cell based on its formula during recalculation.
///
/// # Arguments
/// - `sheet`: Mutable reference to the spreadsheet  
/// - `row`, `col`: The row and column index of the cell to be recalculated  
/// - `v`: A flag to mark whether the cell previously had a formula (`0` if not)  
/// - `recalc`: Set to `1` to indicate recalculation mode (operation functions skip dependency checks)  
/// # Returns:
///  None
/// # Operation:
/// calls the appropriate arithmetic or range function based on the formula type.
pub fn calc(sheet: &mut Spreadsheet, row: usize, col: usize, v: &mut i32, recalc: &mut i32) {
    // Get formula or return early if none exists
    let formula = match sheet.formulas.get(&(row, col)) {
        Some(&formula) => formula,
        None => {
            *v = 1; // Keep existing value
            return;
        }
    };
    *v = 1;
    let (a, (b, c), (d, e)) = formula;
    match a {
        1 => assigncell(sheet, (row, col), (b as usize, c), v, recalc),
        2 => assignvalue(sheet, (row, col), b, v, recalc),
        3 => minimum(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        4 => maximum(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        5 => summation(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        6 => average(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        7 => stdev(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        8 => sleep_cell(sheet, (row, col), (b as usize, c), d, v, recalc),
        9 => additionwithvalues(sheet, (row, col), b, d, v, recalc),
        10 => additionofvalueandcell(sheet, (row, col), b, (d as usize, e), v, recalc),
        11 => additionofcellandvalue(sheet, (row, col), (b as usize, c), d, v, recalc),
        12 => additionwithcells(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        13 => subtractionwithvalues(sheet, (row, col), b, d, v, recalc),
        14 => subtractionofvalueandcell(sheet, (row, col), b, (d as usize, e), v, recalc),
        15 => subtractionofcellandvalue(sheet, (row, col), (b as usize, c), d, v, recalc),
        16 => subtractionwithcells(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        17 => multiplicationwithvalues(sheet, (row, col), b, d, v, recalc),
        18 => multiplicationofvalueandcell(sheet, (row, col), b, (d as usize, e), v, recalc),
        19 => multiplicationofcellandvalue(sheet, (row, col), (b as usize, c), d, v, recalc),
        20 => multiplicationwithcells(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        21 => divisionwithvalues(sheet, (row, col), b, d, v, recalc),
        22 => divisionofvalueandcell(sheet, (row, col), b, (d as usize, e), v, recalc),
        23 => divisionofcellandvalue(sheet, (row, col), (b as usize, c), d, v, recalc),
        24 => divisionwithcells(
            sheet,
            (row, col),
            (b as usize, c),
            (d as usize, e),
            v,
            recalc,
        ),
        _ => {
            *v = 0;
            // return;
        }
    }
}

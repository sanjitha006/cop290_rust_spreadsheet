use crate::formula_1::*;
use crate::spreadsheet::base_26;
use crate::spreadsheet::Spreadsheet;
use std::fs::File;
use std::io::{self, BufRead};
use std::io::{BufWriter, Write}; // allow formula.rs to be used by expression.rs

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

pub fn check(spreadsheet: &Spreadsheet, i: usize, j: usize) -> bool {
    if i < 1 || i > spreadsheet.rows || j < 1 || j > spreadsheet.cols {
        return false;
    }
    true
}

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
                if !check(spreadsheet, *r, *c) {
                    *v = 0;
                    return;
                }
                assignvalue(spreadsheet, (*r - 1, *c - 1), neg * val1, v, recalc);
                if *v == 0 {
                    return;
                }
                spreadsheet
                    .formulas
                    .insert((*r - 1, *c - 1), (2, (neg * val1, 0), (0, 0)));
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
    val1 = 0;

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
            val1 = -10;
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
        if c1 != 0 && !check(spreadsheet, r1, c1) {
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
        if c2 != 0 && !check(spreadsheet, r2, c2) {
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

pub fn group_assign(
    formula: &str,
    var: &str,
    start: usize,
    stop: usize,
    sheet: &mut Spreadsheet,
    v: &mut i32,
) {
    if start > stop {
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

fn get_terminal_size() -> (usize, usize) {
    if let Some((width, height)) = term_size::dimensions() {
        (width, height)
    } else {
        (80, 24) // fallback
    }
}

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

// use std::io::{stdout};
// use crossterm::{terminal::{size}, style::Print, queue};
use crossterm::terminal::size;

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

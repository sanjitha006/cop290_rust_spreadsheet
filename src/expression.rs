use crate::spreadsheet::Spreadsheet;

// use crate::spreadsheet::Spreadsheet::*; // added to access Spreadsheet type
use crate::formula_1::*; // allow formula.rs to be used by expression.rs

pub fn find_r_c(i: usize, input: &str, rows: usize, cols: usize) -> Option<(usize, usize, usize)> {
    let mut r: usize = 0;
    let mut c: usize = 0;
    let chars: Vec<char> = input.chars().collect();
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
    call_by_formulae(spreadsheet, &input[i..], v, &mut recalc, &r, &c);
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
    spreadsheet.cells[(r - 1) as usize][(c - 1) as usize].formula = input[i..].to_string();
    if spreadsheet.cells[(r - 1) as usize][(c - 1) as usize]
        .formula
        .is_empty()
    {
        *v = 0;
        // return;
    }
}

pub fn call_by_formulae(
    spreadsheet: &mut Spreadsheet,
    input: &str,
    v: &mut i32,
    recalc: &mut i32,
    r: &usize,
    c: &usize,
) {
    // let input = &spreadsheet.cells[*r - 1][*c - 1].formula;
    // if input == "000"{let input = &spreadsheet.cells[*r - 1][*c - 1].formula;}
    let l = input.len();
    let r_max = spreadsheet.rows;
    let c_max = spreadsheet.cols;
    let chars: Vec<char> = input.chars().collect();
    let mut i: usize = 0;
    let mut val1: i32;
    // let val2 :i32;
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
                assigncell(spreadsheet, *r - 1, *c - 1, r1 - 1, c1 - 1, v, recalc);
                if *v == 0 {
                    return;
                }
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
                assignvalue(spreadsheet, *r - 1, *c - 1, neg * val1, v, recalc);
                if *v == 0 {
                    return;
                }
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
    // val2 = 0;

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
            *r - 1,
            *c - 1,
            r1 - 1,
            c1 - 1,
            r2 - 1,
            c2 - 1,
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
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
            *r - 1,
            *c - 1,
            r1 - 1,
            c1 - 1,
            r2 - 1,
            c2 - 1,
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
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
            *r - 1,
            *c - 1,
            r1 - 1,
            c1 - 1,
            r2 - 1,
            c2 - 1,
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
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
            *r - 1,
            *c - 1,
            r1 - 1,
            c1 - 1,
            r2 - 1,
            c2 - 1,
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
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
            *r - 1,
            *c - 1,
            r1 - 1,
            c1 - 1,
            r2 - 1,
            c2 - 1,
            v,
            recalc,
        );
        if *v == 0 {
            return;
        }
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
        // if i < l && input.chars().nth(i) != Some(':') { *v = 0; return; }
        // i += 1;
        // let (nr2, nc2, new_i2) = match find_r_c(i, input,r_max,c_max) {
        //     Some(tuple) => tuple,
        //     None => { *v = 0; return; }
        // };
        // r2 = nr2; c2 = nc2; i = new_i2;

        if i < l && input.chars().nth(i) != Some(')') {
            *v = 0;
            return;
        }
        i += 1;
        if i != l {
            *v = 0;
            return;
        }

        sleep_cell(spreadsheet, *r - 1, *c - 1, r1 - 1, c1 - 1, val1, v, recalc);

        if *v == 0 {
            return;
        }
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
        if c1 != 0 {
            if !check(spreadsheet, r1, c1) {
                *v = 0;
                return;
            }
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
            r2 = r2 * 10 + ((chars[i] as usize) - ('0' as usize)) as usize;
            i += 1;
        }
        if i - c2check == 0 {
            *v = 0;
            return;
        }
        if c2 != 0 {
            if !check(spreadsheet, r2, c2) {
                *v = 0;
                return;
            }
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
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    additionofvalueandcell(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            } else {
                if c2 == 0 {
                    additionofcellandvalue(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    additionwithcells(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            }
        }
        if sign == '-' {
            if c1 == 0 {
                if c2 == 0 {
                    subtractionwithvalues(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    subtractionofvalueandcell(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            } else {
                if c2 == 0 {
                    subtractionofcellandvalue(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    subtractionwithcells(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            }
        }
        if sign == '*' {
            if c1 == 0 {
                if c2 == 0 {
                    multiplicationwithvalues(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    multiplicationofvalueandcell(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            } else {
                if c2 == 0 {
                    multiplicationofcellandvalue(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    multiplicationwithcells(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            }
        }
        if sign == '/' {
            if c1 == 0 {
                if c2 == 0 {
                    divisionwithvalues(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    divisionofvalueandcell(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        neg1 * (r1 as i32),
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            } else {
                if c2 == 0 {
                    divisionofcellandvalue(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        neg2 * (r2 as i32),
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                } else {
                    divisionwithcells(
                        spreadsheet,
                        *r - 1,
                        *c - 1,
                        r1 - 1,
                        c1 - 1,
                        r2 - 1,
                        c2 - 1,
                        v,
                        recalc,
                    );
                    if *v == 0 {
                        return;
                    }
                    *v = 1;
                    return;
                }
            }
        }
    }
    *v = 0;
    // return;
}

pub fn calc(sheet: &mut Spreadsheet, r: usize, c: usize, v: &mut i32, recalc: &mut i32) {
    let inp = sheet.cells[r][c].formula.clone();
    call_by_formulae(sheet, &inp[..], v, recalc, &((r) + 1), &((c) + 1));
    *v = 1;
}

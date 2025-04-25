//! This module has functions to perform basic arithmetic operations and range functions on cells in a spreadsheet for recalculation and formula assignment after checking for cyclic dependencies.
use crate::depend::*; // Import depend.rs functions
use crate::spreadsheet::Spreadsheet; // Fixed import for Spreadsheet
use std::collections::HashMap;

/// Performs addition of an integer and a cell's value. ex. `B1=3+A1`
pub fn additionofvalueandcell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    val: i32,
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        // new();
        root.insert((r2, c2), ());
        //// root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val + sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies HashMap
            sheet.dependencies.entry((r2, c2)).or_default();
            // sheet.dependencies.entry((r2, c2)).or_insert_with(HashMap::new);
            sheet
                .dependencies
                .get_mut(&(r2, c2))
                .unwrap()
                .insert((r, c), ());

            // Update formula
            // sheet
            //     .formulas
            //     .insert((r, c), (10, (val, 0), (r2 as i32, c2)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

/// Performs addition of two cell values. ex. `B1=A1+A2`
pub fn additionwithcells(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    fn compute_add(
        sheet: &mut Spreadsheet,
        r: usize,
        c: usize,
        r1: usize,
        c1: usize,
        r2: usize,
        c2: usize,
    ) {
        if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value + sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
    }

    if *recalc == 1 {
        compute_add(sheet, r, c, r1, c1, r2, c2);
        *v = 1;
        return;
    }

    let mut root = HashMap::new();
    // new();
    root.insert((r1, c1), ());
    root.insert((r2, c2), ());

    if check_cycle(sheet, r, c, &root) {
        compute_add(sheet, r, c, r1, c1, r2, c2);
        dfs_remove_depend(sheet, r, c);
        // if !sheet.dependencies.contains_key(&(r2, c2)) {
        //     sheet.dependencies.insert((r2, c2), HashMap::new());
        //     }
        sheet.dependencies.entry((r2, c2)).or_default();
        sheet
            .dependencies
            .get_mut(&(r2, c2))
            .unwrap()
            .insert((r, c), ());
        // if !sheet.dependencies.contains_key(&(r1, c1)) {
        //     sheet.dependencies.insert((r1, c1), HashMap::new());
        //     }
        //sheet.dependencies.entry((r1, c1)).or_insert_with(|| HashMap::new());
        sheet.dependencies.entry((r1, c1)).or_default();
        sheet
            .dependencies
            .get_mut(&(r1, c1))
            .unwrap()
            .insert((r, c), ());

        // sheet
        //     .formulas
        //     .insert((r, c), (12, (r1 as i32, c1), (r2 as i32, c2)));
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        *v = 0;
    }
}

/// Performs addition of a cell's value and an integer. ex. `B1=A1+3`
pub fn additionofcellandvalue(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
        return;
    }

    let mut root = HashMap::new();
    root.insert((r1, c1), ());
    // root.shrink_to_fit();

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        dfs_remove_depend(sheet, r, c);

        // Update dependencies
        // if !sheet.dependencies.contains_key(&(r1, c1)) {
        // sheet.dependencies.insert((r1, c1), HashMap::new());
        // }
        //sheet.dependencies.entry((r1, c1)).or_insert_with(|| HashMap::new());
        sheet.dependencies.entry((r1, c1)).or_default();
        sheet
            .dependencies
            .get_mut(&(r1, c1))
            .unwrap()
            .insert((r, c), ());

        // Store formula
        // sheet
        //     .formulas
        //     .insert((r, c), (12, (val, 0), (r1 as i32, c1)));

        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

/// Performs addition of two integers. ex. `B1=6+3`
pub fn additionwithvalues(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    v1: i32,
    v2: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    sheet.cells[r][c].value = v1 + v2;
    sheet.cells[r][c].is_error = false;
    *v = 1;

    if *recalc == 0 {
        dfs_remove_depend(sheet, r, c);
        recalculate(sheet, r, c);
    }
}

/// Performs multiplication of a cell's value and an integer. ex. `B1=A1*3`
pub fn multiplicationofcellandvalue(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val * sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r1, c1), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val * sheet.cells[r1][c1].value;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies
            // if !sheet.dependencies.contains_key(&(r1, c1)) {
            // sheet.dependencies.insert((r1, c1), HashMap::new());
            // }
            //sheet.dependencies.entry((r1, c1)).or_insert_with(|| HashMap::new());
            sheet.dependencies.entry((r1, c1)).or_default();
            sheet
                .dependencies
                .get_mut(&(r1, c1))
                .unwrap()
                .insert((r, c), ());

            // Store formula
            // sheet
            //     .formulas
            //     .insert((r, c), (13, (val, 0), (r1 as i32, c1)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }

        *v = 1;
    }
}

/// Performs multiplication of two cell values. ex. `B1=A1*A2`
pub fn multiplicationwithcells(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value * sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r1, c1), ());
        root.insert((r2, c2), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value * sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies
            // if !sheet.dependencies.contains_key(&(r1, c1)) {
            // sheet.dependencies.insert((r1, c1), HashMap::new());}

            //sheet.dependencies.entry((r1, c1)).or_insert_with(|| HashMap::new());
            sheet.dependencies.entry((r1, c1)).or_default();

            sheet
                .dependencies
                .get_mut(&(r1, c1))
                .unwrap()
                .insert((r, c), ());

            // if !sheet.dependencies.contains_key(&(r2, c2)) {
            // sheet.dependencies.insert((r2, c2), HashMap::new());}
            sheet.dependencies.entry((r2, c2)).or_default();
            sheet
                .dependencies
                .get_mut(&(r2, c2))
                .unwrap()
                .insert((r, c), ());

            // Store formula
            // sheet
            //     .formulas
            //     .insert((r, c), (14, (r1 as i32, c1), (r2 as i32, c2)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }

        *v = 1;
    }
}

/// Performs multiplication of an integer and a cell's value. ex. `B1=3*A1`
pub fn multiplicationofvalueandcell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    val: i32,
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val * sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r2, c2), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val * sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies
            // if !sheet.dependencies.contains_key(&(r2, c2)) {
            // sheet.dependencies.insert((r2, c2), HashMap::new());
            // }
            sheet.dependencies.entry((r2, c2)).or_default();
            //sheet.dependencies.entry((r2, c2)).or_insert_with(|| HashMap::new());
            sheet
                .dependencies
                .get_mut(&(r2, c2))
                .unwrap()
                .insert((r, c), ());

            // Store formula
            // sheet
            //     .formulas
            //     .insert((r, c), (15, (val, 0), (r2 as i32, c2)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }

        *v = 1;
    }
}

/// Performs multiplication of two integers. ex. `B1=6*3`
pub fn multiplicationwithvalues(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    v1: i32,
    v2: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    sheet.cells[r][c].value = v1 * v2;
    sheet.cells[r][c].is_error = false;
    *v = 1;

    if *recalc == 0 {
        dfs_remove_depend(sheet, r, c);
        recalculate(sheet, r, c);
    }
}

/// Performs subtraction of two cell values ex. `B1=A1-A2`
pub fn subtractionwithcells(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value - sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r1, c1), ());
        root.insert((r2, c2), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value - sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies
            // if !sheet.dependencies.contains_key(&(r1, c1)) {
            // sheet.dependencies.insert((r1, c1), HashMap::new());}
            //sheet.dependencies.entry((r1, c1)).or_insert_with(|| HashMap::new());
            sheet.dependencies.entry((r1, c1)).or_default();
            sheet
                .dependencies
                .get_mut(&(r1, c1))
                .unwrap()
                .insert((r, c), ());

            // if !sheet.dependencies.contains_key(&(r2, c2)) {
            // sheet.dependencies.insert((r2, c2), HashMap::new());}
            sheet.dependencies.entry((r2, c2)).or_default();
            //sheet.dependencies.entry((r2, c2)).or_insert_with(|| HashMap::new());
            sheet
                .dependencies
                .get_mut(&(r2, c2))
                .unwrap()
                .insert((r, c), ());

            // Store formula
            // sheet
            //     .formulas
            //     .insert((r, c), (16, (r1 as i32, c1), (r2 as i32, c2)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

/// Performs subtraction of 2 integers. ex. `B1=6-3`
pub fn subtractionwithvalues(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    v1: i32,
    v2: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    sheet.cells[r][c].value = v1 - v2;
    sheet.cells[r][c].is_error = false;
    *v = 1;

    if *recalc == 0 {
        dfs_remove_depend(sheet, r, c);
        recalculate(sheet, r, c);
        *v = 1;
    }
}

/// Performs subtraction of a cell's value and an integer. ex. `B1=A1-3`
pub fn subtractionofcellandvalue(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value - val;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r1, c1), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value - val;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies
            // if !sheet.dependencies.contains_key(&(r1, c1)) {
            // sheet.dependencies.insert((r1, c1), HashMap::new());}

            //sheet.dependencies.entry((r1, c1)).or_insert_with(|| HashMap::new());
            sheet.dependencies.entry((r1, c1)).or_default();
            sheet
                .dependencies
                .get_mut(&(r1, c1))
                .unwrap()
                .insert((r, c), ());

            // Store formula
            // sheet
            //     .formulas
            //     .insert((r, c), (17, (val, 0), (r1 as i32, c1)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

/// Performs subtraction of an integer and a cell's value. ex. `B1=A1-3`
pub fn subtractionofvalueandcell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    val: i32,
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val - sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r2, c2), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val - sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            dfs_remove_depend(sheet, r, c);

            // Update dependencies
            //if !sheet.dependencies.contains_key(&(r2, c2)) {
            //sheet.dependencies.insert((r2, c2), HashMap::new());}
            sheet.dependencies.entry((r2, c2)).or_default();
            sheet
                .dependencies
                .get_mut(&(r2, c2))
                .unwrap()
                .insert((r, c), ());

            // Store formula
            // sheet
            //     .formulas
            //     .insert((r, c), (18, (val, 0), (r2 as i32, c2)));

            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

/// Performs division of two cell values (round to floor integer), if second cell's value is 0, marks ERR in the cell. ex. `B1=A1/A2`
pub fn divisionwithcells(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if sheet.cells[r2][c2].value == 0
            || sheet.cells[r1][c1].is_error
            || sheet.cells[r2][c2].is_error
        {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value / sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
        return;
    }

    let mut root = HashMap::new();
    root.insert((r1, c1), ());
    root.insert((r2, c2), ());
    // root.shrink_to_fit();

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r2][c2].value == 0
            || sheet.cells[r1][c1].is_error
            || sheet.cells[r2][c2].is_error
        {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value / sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        dfs_remove_depend(sheet, r, c);

        // Update dependencies
        // if !sheet.dependencies.contains_key(&(r1, c1)) {
        //sheet.dependencies.insert((r1, c1), HashMap::new());
        sheet.dependencies.entry((r1, c1)).or_default();
        sheet
            .dependencies
            .get_mut(&(r1, c1))
            .unwrap()
            .insert((r, c), ());

        //if !sheet.dependencies.contains_key(&(r2, c2)) {
        //sheet.dependencies.insert((r2, c2), HashMap::new());}
        sheet.dependencies.entry((r2, c2)).or_default();
        sheet
            .dependencies
            .get_mut(&(r2, c2))
            .unwrap()
            .insert((r, c), ());

        // Store formula
        // sheet
        //     .formulas
        //     .insert((r, c), (19, (r1 as i32, c1), (r2 as i32, c2)));

        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

/// Performs division of a cell's value and an integer (round to floor integer), if integer is 0, marks ERR in the cell. ex. `B1=A1/3`
pub fn divisionofcellandvalue(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        *v = 1;
        if val == 0 || sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value / val;
            sheet.cells[r][c].is_error = false;
        }
        return;
    }

    let mut root = HashMap::new();
    root.insert((r1, c1), ());
    // root.shrink_to_fit();

    if check_cycle(sheet, r, c, &root) {
        if val == 0 || sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value / val;
            sheet.cells[r][c].is_error = false;
        }
        dfs_remove_depend(sheet, r, c);

        // Update dependencies
        // if !sheet.dependencies.contains_key(&(r1, c1)) {
        // sheet.dependencies.insert((r1, c1), HashMap::new());}
        sheet.dependencies.entry((r1, c1)).or_default();
        sheet
            .dependencies
            .get_mut(&(r1, c1))
            .unwrap()
            .insert((r, c), ());

        // Store formula
        // sheet
        //     .formulas
        //     .insert((r, c), (20, (val, 0), (r1 as i32, c1)));

        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

/// Performs division of an integer and a cell's value (round to floor integer), if cell value is 0, marks ERR in the cell. ex. `B1=3/A1`
pub fn divisionofvalueandcell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    val: i32,
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        *v = 1;
        if sheet.cells[r2][c2].value == 0 || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val / sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        return;
    }

    let mut root = HashMap::new();
    root.insert((r2, c2), ());
    // root.shrink_to_fit();

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r2][c2].value == 0 || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val / sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        dfs_remove_depend(sheet, r, c);

        // Update dependencies
        //if !sheet.dependencies.contains_key(&(r2, c2)) {
        //sheet.dependencies.insert((r2, c2), HashMap::new());}
        sheet.dependencies.entry((r2, c2)).or_default();
        sheet
            .dependencies
            .get_mut(&(r2, c2))
            .unwrap()
            .insert((r, c), ());

        // Store formula
        // sheet
        //     .formulas
        //     .insert((r, c), (21, (val, 0), (r2 as i32, c2)));

        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

/// Performs division of two values (floor integer) if second value is 0, marks ERR in the cell. ex. `B1=3/2`
pub fn divisionwithvalues(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    v1: i32,
    v2: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if v2 == 0 {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = v1 / v2;
        sheet.cells[r][c].is_error = false;
    }
    *v = 1;

    if *recalc == 0 {
        dfs_remove_depend(sheet, r, c);
        recalculate(sheet, r, c);
    }
}

/// Assigns an integer to a cell. ex. `A1=5`
pub fn assignvalue(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 0 {
        dfs_remove_depend(sheet, r, c);
        let cell = &mut sheet.cells[r][c];
        cell.value = val;
        cell.is_error = false;
        sheet.formulas.insert((r, c), (2, (val, 0), (0, 0)));
        recalculate(sheet, r, c);
    } else {
        let cell = &mut sheet.cells[r][c];
        cell.value = val;
        cell.is_error = false;
    }

    *v = 1;
}

/// Assigns a cell's value to another cell . ex. `B1=A1`
pub fn assigncell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        let source = &sheet.cells[r1][c1];
        if source.is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = source.value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
        return;
    }

    let mut root = HashMap::new();
    root.insert((r1, c1), ());
    // root.shrink_to_fit();

    if check_cycle(sheet, r, c, &root) {
        let source = &sheet.cells[r1][c1];
        if source.is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = source.value;
            sheet.cells[r][c].is_error = false;
        }
        dfs_remove_depend(sheet, r, c);

        // Update dependencies
        // if !sheet.dependencies.contains_key(&(r1, c1)) {
        // sheet.dependencies.insert((r1, c1), HashMap::new());}
        sheet.dependencies.entry((r1, c1)).or_default();
        sheet
            .dependencies
            .get_mut(&(r1, c1))
            .unwrap()
            .insert((r, c), ());

        // Store formula
        // sheet.formulas.insert((r, c), (22, (0, 0), (r1 as i32, c1)));
        //dbt
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        *v = 0;
    }
}

/// Assigns the minimum value of a range of cells in a spreadsheet. ex. `C1=MIN(A1:B2)`
pub fn minimum(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 1 {
        let mut min_val = i32::MAX;
        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    sheet.cells[r][c].is_error = true;
                    *v = 1;
                    return;
                }
                min_val = min_val.min(cell.value);
            }
        }
        sheet.cells[r][c].value = min_val;
        sheet.cells[r][c].is_error = false;
        *v = 1;
        return;
    }

    // let cell_count = (r2 - r1 + 1) * (c2 - c1 + 1);
    let mut root = HashMap::new();
    // make_dependency_map(cell_count);
    let mut _err = false;
    let mut min_val = i32::MAX;

    // Collect all cells in range
    let cells: Vec<_> = (r1..=r2)
        .flat_map(|i| (c1..=c2).map(move |j| (i, j)))
        .collect();

    // Process cells
    for &(i, j) in &cells {
        let cell = &sheet.cells[i][j];
        if cell.is_error {
            _err = true;
        }
        if !_err {
            min_val = min_val.min(cell.value);
        }
        root.insert((i, j), ());
    }

    if !check_cycle(sheet, r, c, &root) {
        *v = 0;
        return;
    }

    // Update cell value
    if _err {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = min_val;
        sheet.cells[r][c].is_error = false;
    }

    // Update dependencies efficiently
    dfs_remove_depend(sheet, r, c);
    // update_cell_dependencies(sheet, r, c, &cells);
    for i in r1..=r2 {
        for j in c1..=c2 {
            // if !sheet.dependencies.contains_key(&(i, j)) {
            // sheet.dependencies.insert((i, j), HashMap::new());}
            sheet.dependencies.entry((i, j)).or_default();
            sheet
                .dependencies
                .get_mut(&(i, j))
                .unwrap()
                .insert((r, c), ());
        }
    }

    // sheet
    //     .formulas
    //     .insert((r, c), (23, (r1 as i32, c1), (r2 as i32, c2)));
    recalculate(sheet, r, c);
    *v = 1;
}

/// Asssigns the maximum value of a range of cells in a spreadsheet. EX. `C1=MAX(A1:B2)`
pub fn maximum(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 1 {
        let mut max_val = i32::MIN;
        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    sheet.cells[r][c].is_error = true;
                    *v = 1;
                    return;
                }
                max_val = max_val.max(cell.value);
            }
        }
        sheet.cells[r][c].value = max_val;
        sheet.cells[r][c].is_error = false;
        *v = 1;
        return;
    }

    let mut root = HashMap::new();
    let mut _err = false;
    let mut max_val = i32::MIN;

    for i in r1..=r2 {
        for j in c1..=c2 {
            let cell = &sheet.cells[i][j];
            if cell.is_error {
                _err = true;
            }
            if !_err {
                max_val = max_val.max(cell.value);
            }
            root.insert((i, j), ());
        }
    }
    // root.shrink_to_fit();

    if !check_cycle(sheet, r, c, &root) {
        *v = 0;
        return;
    }

    if _err {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = max_val;
        sheet.cells[r][c].is_error = false;
    }
    dfs_remove_depend(sheet, r, c);
    for i in r1..=r2 {
        for j in c1..=c2 {
            // if !sheet.dependencies.contains_key(&(i, j)) {
            // sheet.dependencies.insert((i, j), HashMap::new());}
            sheet.dependencies.entry((i, j)).or_default();
            sheet
                .dependencies
                .get_mut(&(i, j))
                .unwrap()
                .insert((r, c), ());
        }
    }
    // sheet
    //     .formulas
    //     .insert((r, c), (24, (r1 as i32, c1), (r2 as i32, c2)));
    recalculate(sheet, r, c);
    *v = 1;
}

/// Assigns the sum of a range of cells in a spreadsheet ex. `C1=SUM(A1:B2)`
pub fn summation(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 1 {
        let mut total: i64 = 0;
        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    sheet.cells[r][c].is_error = true;
                    *v = 1;
                    return;
                }
                total += cell.value as i64;
            }
        }

        sheet.cells[r][c].value = total as i32;
        sheet.cells[r][c].is_error = false;
        *v = 1;
        return;
    }

    let mut root = HashMap::new();
    let mut _err = false;
    let mut total: i64 = 0;

    for i in r1..=r2 {
        for j in c1..=c2 {
            let cell = &sheet.cells[i][j];
            if cell.is_error {
                _err = true;
            }
            if !_err {
                total += cell.value as i64;
            }
            root.insert((i, j), ());
        }
    }
    // root.shrink_to_fit();

    if !check_cycle(sheet, r, c, &root) {
        *v = 0;
        return;
    }

    if _err {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = total as i32;
        sheet.cells[r][c].is_error = false;
    }
    dfs_remove_depend(sheet, r, c);
    for i in r1..=r2 {
        for j in c1..=c2 {
            // if !sheet.dependencies.contains_key(&(i, j)) {
            // sheet.dependencies.insert((i, j), HashMap::new());
            sheet.dependencies.entry((i, j)).or_default();

            sheet
                .dependencies
                .get_mut(&(i, j))
                .unwrap()
                .insert((r, c), ());
        }
    }
    // sheet
    //     .formulas
    //     .insert((r, c), (25, (r1 as i32, c1), (r2 as i32, c2)));
    recalculate(sheet, r, c);
    *v = 1;
}

/// Assigns the average of a range of cells in a spreadsheet ex. `C1=AVERAGE(A1:B2)`
pub fn average(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 0 {
        let mut root = HashMap::new();
        // new()
        let mut _err = false;
        let mut req: i64 = 0;
        let mut count = 0;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    _err = true;
                } else {
                    req += cell.value as i64;
                }

                root.insert((i, j), ());
                count += 1;
            }
        }

        let has_cycle = check_cycle(sheet, r, c, &root);
        if !has_cycle || count == 0 {
            *v = 0;
            return;
        }

        if !_err {
            sheet.cells[r][c].value = (req / count as i64) as i32;
            sheet.cells[r][c].is_error = false;
        } else {
            sheet.cells[r][c].is_error = true;
        }
        dfs_remove_depend(sheet, r, c);
        for i in r1..=r2 {
            for j in c1..=c2 {
                // if !sheet.dependencies.contains_key(&(i, j)) {
                // sheet.dependencies.insert((i, j), HashMap::new());
                sheet.dependencies.entry((i, j)).or_default();
                // ::new());

                sheet
                    .dependencies
                    .get_mut(&(i, j))
                    .unwrap()
                    .insert((r, c), ());
            }
        }
        // sheet
        //     .formulas
        //     .insert((r, c), (26, (r1 as i32, c1), (r2 as i32, c2)));
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        let mut req: i64 = 0;
        let mut count = 0;
        let mut _err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    sheet.cells[r][c].is_error = true;
                    _err = true;
                    *v = 1;
                    return;
                }
                req += cell.value as i64;
                count += 1;
            }
        }

        if count == 0 {
            *v = 0;
            return;
        }

        sheet.cells[r][c].value = (req / count as i64) as i32;
        sheet.cells[r][c].is_error = false;
        *v = 1;
    }
}

/// Assigns the standard deviation of a range of cells ex. C1=STDEV(A1:A10)
pub fn stdev(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    (r2, c2): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    let mut sum = 0;
    let mut sum_sq = 0;
    let mut count = 0;

    if *recalc == 0 {
        let mut root = HashMap::new();
        // new()
        let mut _err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    _err = true;
                } else {
                    let val = cell.value;
                    sum += val;
                    //sum_sq += val * val;
                }
                root.insert((i, j), ());
                count += 1;
            }
        }

        let has_cycle = check_cycle(sheet, r, c, &root);
        if !has_cycle || count < 2 {
            *v = 0;
            return;
        }

        if !_err {
            let mean = sum / count as i32;
            for i in r1..=r2 {
                for j in c1..=c2 {
                    let cell = &sheet.cells[i][j];
                    if !cell.is_error {
                        let val = cell.value;
                        sum_sq += (val - mean) * (val - mean);
                    }
                }
            }
            let variance = (sum_sq / count) as f64;
            let std_dev = variance.sqrt();
            sheet.cells[r][c].value = std_dev.round() as i32;
            sheet.cells[r][c].is_error = false;
        } else {
            sheet.cells[r][c].is_error = true;
        }
        dfs_remove_depend(sheet, r, c);
        for i in r1..=r2 {
            for j in c1..=c2 {
                // if !sheet.dependencies.contains_key(&(i, j)) {
                // sheet.dependencies.insert((i, j), HashMap::new());
                sheet.dependencies.entry((i, j)).or_default();

                sheet
                    .dependencies
                    .get_mut(&(i, j))
                    .unwrap()
                    .insert((r, c), ());
            }
        }
        // sheet
        //     .formulas
        //     .insert((r, c), (27, (r1 as i32, c1), (r2 as i32, c2)));
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        let mut _err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    sheet.cells[r][c].is_error = true;
                    _err = true;
                    *v = 1;
                    return;
                }
                let val = cell.value;
                sum += val;
                count += 1;
            }
        }

        if count < 2 {
            *v = 0;
            return;
        }

        let mean = sum / count as i32;
            for i in r1..=r2 {
                for j in c1..=c2 {
                    let cell = &sheet.cells[i][j];
                    if !cell.is_error {
                        let val = cell.value;
                        sum_sq += (val - mean) * (val - mean);
                    }
                }
            }
        let variance = (sum_sq / count) as f64;
        let std_dev = variance.sqrt();
        sheet.cells[r][c].value = std_dev.round() as i32;
        sheet.cells[r][c].is_error = false;
        *v = 1;
    }
}

use std::thread::sleep;
use std::time::Duration;

/// Sleep function for a cell (in seconds) ex. C1=SLEEP(A1) or C1=SLEEP(5)
pub fn sleep_cell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 1 {
        if val >= 0 {
            sleep(Duration::from_secs(val as u64));
            sheet.cells[r][c].value = val;
            sheet.cells[r][c].is_error = false;
            *v = 1;
        } else {
            if !sheet.cells[r1][c1].is_error {
                let sleep_val = sheet.cells[r1][c1].value;
                if sleep_val >= 0 {
                    sleep(Duration::from_secs(sleep_val as u64));
                }
                sheet.cells[r][c].value = sleep_val;
                sheet.cells[r][c].is_error = false;
            } else {
                sheet.cells[r][c].is_error = true;
            }
            *v = 1;
        }
        return;
    }

    if val >= 0 {
        sleep(Duration::from_secs(val as u64));
        dfs_remove_depend(sheet, r, c);
        sheet.cells[r][c].value = val;
        sheet.cells[r][c].is_error = false;
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        let mut root = HashMap::new();
        root.insert((r1, c1), ());
        // root.shrink_to_fit();

        if check_cycle(sheet, r, c, &root) {
            if !sheet.cells[r1][c1].is_error {
                let sleep_val = sheet.cells[r1][c1].value;
                if sleep_val > 0 {
                    sleep(Duration::from_secs(sleep_val as u64));
                }
                sheet.cells[r][c].value = sleep_val;
                sheet.cells[r][c].is_error = false;
            } else {
                sheet.cells[r][c].is_error = true;
            }
            dfs_remove_depend(sheet, r, c);
            // if !sheet.dependencies.contains_key(&(r1, c1)) {
            // sheet.dependencies.insert((r1, c1), HashMap::new());
            sheet.dependencies.entry((r1, c1)).or_default();

            sheet
                .dependencies
                .get_mut(&(r1, c1))
                .unwrap()
                .insert((r, c), ());
            // sheet
            //     .formulas
            //     .insert((r, c), (28, (val, 0), (r1 as i32, c1)));
            recalculate(sheet, r, c);
            *v = 1;
        } else {
            *v = 0;
        }
    }
}

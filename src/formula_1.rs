use crate::depend::*; // Import depend.rs functions
use crate::spreadsheet::Spreadsheet; // Fixed import for Spreadsheet
use std::collections::BTreeSet;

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
        let mut root = BTreeSet::new();
        insert(&mut root, r2, c2);
        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val + sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r2][c2].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

pub fn additionwithcells(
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
            sheet.cells[r][c].value = sheet.cells[r1][c1].value + sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
        return;
    }

    let mut root = BTreeSet::new();
    insert(&mut root, r1, c1);
    insert(&mut root, r2, c2);

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value + sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
            //if val not changed dont recalculate
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        insert(&mut sheet.cells[r1][c1].radj, r, c);
        insert(&mut sheet.cells[r2][c2].radj, r, c);
        sheet.cells[r][c].adj = root;
        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }
    *v = 1;
}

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

    let mut root = BTreeSet::new();
    insert(&mut root, r1, c1);

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        insert(&mut sheet.cells[r1][c1].radj, r, c);
        sheet.cells[r][c].adj = root;
        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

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
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r][c].adj.clear();
        recalculate(sheet, r, c);
    }
}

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
        let mut root = BTreeSet::new();
        insert(&mut root, r1, c1);

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val * sheet.cells[r1][c1].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r1][c1].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }

        *v = 1;
    }
}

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
        let mut root = BTreeSet::new();
        insert(&mut root, r1, c1);
        insert(&mut root, r2, c2);

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value * sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r1][c1].radj, r, c);
            insert(&mut sheet.cells[r2][c2].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }

        *v = 1;
    }
}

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
        let mut root = BTreeSet::new();
        insert(&mut root, r2, c2);

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val * sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r2][c2].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }

        *v = 1;
    }
}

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
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r][c].adj.clear();
        recalculate(sheet, r, c);
    }
}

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
        let mut root = BTreeSet::new();
        insert(&mut root, r1, c1);
        insert(&mut root, r2, c2);

        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value - sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r1][c1].radj, r, c);
            insert(&mut sheet.cells[r2][c2].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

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
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r][c].adj = BTreeSet::new();
        recalculate(sheet, r, c);
        *v = 1;
    }
}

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
        let mut root = BTreeSet::new();
        insert(&mut root, r1, c1);
        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r1][c1].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value - val;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r1][c1].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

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
        let mut root = BTreeSet::new();
        insert(&mut root, r2, c2);
        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val - sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r2][c2].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}

pub fn divisionwithcells(
    // sheet: &mut Spreadsheet,
    // r: i32, c: i32,
    // r1: i32, c1: i32,
    // r2: i32, c2: i32,
    // v: &mut i32,
    // recalc: &mut i32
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

    let mut root = BTreeSet::new();
    insert(&mut root, r1, c1);
    insert(&mut root, r2, c2);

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
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        insert(&mut sheet.cells[r1][c1].radj, r, c);
        insert(&mut sheet.cells[r2][c2].radj, r, c);
        sheet.cells[r][c].adj = root;
        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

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

    let mut root = BTreeSet::new();
    insert(&mut root, r1, c1);
    if check_cycle(sheet, r, c, &root) {
        if val == 0 || sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value / val;
            sheet.cells[r][c].is_error = false;
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        insert(&mut sheet.cells[r1][c1].radj, r, c);
        sheet.cells[r][c].adj = root;
        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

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

    let mut root = BTreeSet::new();
    insert(&mut root, r2, c2);

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r2][c2].value == 0 || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val / sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        insert(&mut sheet.cells[r2][c2].radj, r, c);
        sheet.cells[r][c].adj = root;
        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }

    *v = 1;
}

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
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r][c].adj = BTreeSet::new();
        recalculate(sheet, r, c);
    }
}

pub fn assignvalue(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    val: i32,
    v: &mut i32,
    recalc: &mut i32,
) {
    if *recalc == 0 {
        let depends_on = &sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, depends_on, r, c);
        let cell = &mut sheet.cells[r][c];
        cell.value = val;
        cell.is_error = false;
        cell.adj = BTreeSet::new();
        recalculate(sheet, r, c);
    } else {
        let cell = &mut sheet.cells[r][c];
        cell.value = val;
        cell.is_error = false;
    }

    *v = 1;
}

pub fn assigncell(
    sheet: &mut Spreadsheet,
    (r, c): (usize, usize),
    (r1, c1): (usize, usize),
    v: &mut i32,
    recalc: &mut i32,
) {
    // ======= Recalculation Mode =======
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

    let mut root = BTreeSet::new();
    insert(&mut root, r1, c1);
    // insert(&BTreeSet::new(), r1, c1);

    if check_cycle(sheet, r, c, &root) {
        let source = &sheet.cells[r1][c1];
        if source.is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = source.value;
            sheet.cells[r][c].is_error = false;
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        insert(&mut sheet.cells[r1][c1].radj, r, c);
        sheet.cells[r][c].adj = root;
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        // A cycle was detected – rollback to the previous state.
        *v = 0;
    }
}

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

    let mut root: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut _err = false;
    let mut min_val = i32::MAX;

    for i in r1..=r2 {
        for j in c1..=c2 {
            let cell = &sheet.cells[i][j];
            if cell.is_error {
                _err = true;
            }
            if !_err {
                min_val = min_val.min(cell.value);
            }
            insert(&mut root, i, j);
        }
    }

    if !check_cycle(sheet, r, c, &root) {
        *v = 0;
        return;
    }

    // Update the current cell based on error state
    if _err {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = min_val;
        sheet.cells[r][c].is_error = false;
    }
    let root_depends_on = sheet.cells[r][c].adj.clone();
    dfs_remove_depend(sheet, &root_depends_on, r, c);
    for i in r1..=r2 {
        for j in c1..=c2 {
            insert(&mut sheet.cells[i][j].radj, r, c);
        }
    }
    sheet.cells[r][c].adj = root;
    recalculate(sheet, r, c);
    *v = 1;
}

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

    // ======= Recalculation Mode =======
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

    let mut root: BTreeSet<(usize, usize)> = BTreeSet::new();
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
            insert(&mut root, i, j);
        }
    }

    if !check_cycle(sheet, r, c, &root) {
        // Cycle detected — rollback

        *v = 0;
        return;
    }

    // Update the current cell based on error state
    if _err {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = max_val;
        sheet.cells[r][c].is_error = false;
    }
    let root_depends_on = sheet.cells[r][c].adj.clone();
    dfs_remove_depend(sheet, &root_depends_on, r, c);
    for i in r1..=r2 {
        for j in c1..=c2 {
            insert(&mut sheet.cells[i][j].radj, r, c);
        }
    }
    sheet.cells[r][c].adj = root;
    recalculate(sheet, r, c);
    *v = 1;
}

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

    // If we are recalculating, simply iterate and sum up the values.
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

    // Save previous cell values and dependency information.

    let mut root: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut _err = false;
    let mut total: i64 = 0;

    // Iterate over the region and update the dependency graph.
    for i in r1..=r2 {
        for j in c1..=c2 {
            let cell = &sheet.cells[i][j];
            if cell.is_error {
                _err = true;
            }
            if !_err {
                total += cell.value as i64;
            }
            insert(&mut root, i, j);
        }
    }

    // If a cycle is detected, restore the old dependencies and value.
    if !check_cycle(sheet, r, c, &root) {
        *v = 0;
        return;
    }

    // Update the cell error state and value depending on whether an error occurred
    if _err {
        sheet.cells[r][c].is_error = true;
    } else {
        sheet.cells[r][c].value = total as i32;
        sheet.cells[r][c].is_error = false;
    }
    let root_depends_on = sheet.cells[r][c].adj.clone();
    dfs_remove_depend(sheet, &root_depends_on, r, c);
    for i in r1..=r2 {
        for j in c1..=c2 {
            insert(&mut sheet.cells[i][j].radj, r, c);
        }
    }
    sheet.cells[r][c].adj = root;
    recalculate(sheet, r, c);
    *v = 1;
}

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
        let mut root: BTreeSet<(usize, usize)> = BTreeSet::new();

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

                insert(&mut root, i, j);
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
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        for i in r1..=r2 {
            for j in c1..=c2 {
                insert(&mut sheet.cells[i][j].radj, r, c);
            }
        }
        sheet.cells[r][c].adj = root;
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

    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    let mut count = 0;

    if *recalc == 0 {
        let mut root: BTreeSet<(usize, usize)> = BTreeSet::new();
        // root = Some(updated);
        let mut _err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i][j];
                if cell.is_error {
                    _err = true;
                } else {
                    let val = cell.value as f64;
                    sum += val;
                    sum_sq += val * val;
                }
                insert(&mut root, i, j);
                count += 1;
            }
        }

        let has_cycle = check_cycle(sheet, r, c, &root);
        if !has_cycle || count < 2 {
            *v = 0;
            return;
        }

        if !_err {
            let mean = sum / count as f64;
            let variance = (sum_sq / count as f64) - (mean * mean);
            let std_dev = variance.sqrt();
            sheet.cells[r][c].value = std_dev.round() as i32;
            sheet.cells[r][c].is_error = false;
        } else {
            sheet.cells[r][c].is_error = true;
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        for i in r1..=r2 {
            for j in c1..=c2 {
                insert(&mut sheet.cells[i][j].radj, r, c);
            }
        }
        sheet.cells[r][c].adj = root;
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
                let val = cell.value as f64;
                sum += val;
                sum_sq += val * val;
                count += 1;
            }
        }

        if count < 2 {
            *v = 0;
            return;
        }

        let mean = sum / count as f64;
        let variance = (sum_sq / count as f64) - (mean * mean);
        let std_dev = variance.sqrt();
        sheet.cells[r][c].value = std_dev.round() as i32;
        sheet.cells[r][c].is_error = false;
        *v = 1;
    }
}

use std::thread::sleep;
use std::time::Duration;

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

        let depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &depends_on, r, c);
        sheet.cells[r][c].adj.clear();
        sheet.cells[r][c].value = val;
        sheet.cells[r][c].is_error = false;
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        // Save old dependencies

        // let root = insert(&BTreeSet::new(), r1, c1);
        let mut root = BTreeSet::new();
        insert(&mut root, r1, c1);
        // Check cycle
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
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            insert(&mut sheet.cells[r1][c1].radj, r, c);
            // sheet.cells[r1][c1].radj = root_d;
            sheet.cells[r][c].adj = root;

            recalculate(sheet, r, c);
            *v = 1;
        } else {
            *v = 0;
        }
    }
}

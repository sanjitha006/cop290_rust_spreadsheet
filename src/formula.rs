
pub fn additionwithcells(
    sheet: &mut Spreadsheet,
    r: usize, c: usize,
    r1: usize, c1: usize,
    r2: usize, c2: usize,
    v: &mut i32, recalc: &mut i32) 
    {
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
    root = insert(root, r1, c1);
    root = insert(root, r2, c2);

    if check_cycle(sheet, r, c,&root) {
        if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = sheet.cells[r1][c1].value + sheet.cells[r2][c2].value;
            sheet.cells[r][c].is_error = false;
            //if val not changed dont recalculate
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj, r, c);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj, r, c);
        sheet.cells[r][c].adj =root;
        recalculate(sheet, r, c);
    } else {
        *v = 0;
        return;
    }
    *v = 1;
}

pub fn additionofcellandvalue(
    sheet: &mut Spreadsheet,
    r: usize,
    c: usize,
    r1: usize,
    c1: usize,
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
    root = insert(root, r1, c1);

    if check_cycle(sheet, r, c, &root) {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj, r, c);
        sheet.cells[r][c].adj=root;
        recalculate(sheet, r, c);
    } else {
        
        *v = 0;
        return;
    }

    *v = 1;
}

pub fn additionofvalueandcell(
    sheet: &mut Spreadsheet,
    r: usize,
    c: usize,
    val: i32,
    r2: usize,
    c2: usize,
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
        
        let mut root =BTreeSet::new();
        root = insert(root, r2, c2);
        if check_cycle(sheet, r, c, &root) {
            if sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = val + sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj, r, c);
            sheet.cells[r][c].adj = root;
            recalculate(sheet, r, c);
        } else {
            *v = 0;
            return;
        }
        *v = 1;
    }
}


pub fn additionwithvalues(
    sheet: &mut Spreadsheet,
    r: usize,
    c: usize,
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
        *v = 1;
    }
}


pub fn minimum(
    sheet: &mut Spreadsheet,
    r: usize,
    c: usize,
    r1: usize,
    c1: usize,
    r2: usize,
    c2: usize,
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
            root = insert(root, i, j);
            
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
            sheet.cells[i][j].radj = insert(sheet.cells[i][j].radj, r, c);
        }
    }
    sheet.cells[r][c].adj = root;
    recalculate(sheet, r, c);
    *v = 1;
}

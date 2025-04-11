use crate::spreadsheet::Spreadsheet; // Fixed import for Spreadsheet
use crate::depend::*; // Import depend.rs functions
use std::collections::BTreeSet;
pub fn additionofcellandvalue(
    sheet: &mut Spreadsheet,
    r: usize, c: usize,
    r1: usize, c1: usize,
    val: i32,
    v: &mut i32,
    recalc: &mut i32)
    {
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

    let old_adj = sheet.cells[r][c].adj.clone();
    let old_radj = sheet.cells[r][c].radj.clone();
    let root_depends_on = sheet.cells[r][c].adj.clone();
    dfs_remove_depend(sheet, &root_depends_on, r, c);

    let mut root = BTreeSet::new();
    root = insert(root, r1, c1);

    sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
    sheet.cells[r][c].adj =root.clone();
    // .unwrap_or_default();

    if check_cycle(sheet, r, c) {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        recalculate(sheet, r, c);
    } else {
        sheet.cells[r][c].adj = old_adj;
        sheet.cells[r][c].radj = old_radj;
        dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
        delete_node(&mut sheet.cells[r1][c1].radj, r, c);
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
            if sheet.cells[r2 as usize][c2 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    val + sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            *v = 1;
        } else {
            let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
            let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
            let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
    
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set, r2,c2),
                None => insert(BTreeSet::new(), r2,c2),
            };
            root = Some(updated);
            sheet.cells[r2 as usize][c2 as usize].radj =
                insert(sheet.cells[r2 as usize][c2 as usize].radj.clone(), r, c);
            sheet.cells[r as usize][c as usize].adj =root.unwrap_or_default();
            // .clone();
            // .unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r2 as usize][c2 as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                } else {
                    sheet.cells[r as usize][c as usize].value =
                        val + sheet.cells[r2 as usize][c2 as usize].value;
                    sheet.cells[r as usize][c as usize].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r as usize][c as usize].adj = old_adj;
                sheet.cells[r as usize][c as usize].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
                delete_node(&mut sheet.cells[r2 as usize][c2 as usize].radj, r, c);
                *v = 0;
                return;
            }
            *v = 1;
        }
    }
    
    pub fn additionwithcells(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1: usize, c1: usize,
        r2: usize, c2: usize,
        v: &mut i32, recalc: &mut i32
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
    
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
    
        let mut root = BTreeSet::new();
        root = insert(root, r1, c1);
        root = insert(root, r2, c2);
    
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r][c].adj =root.clone();
        // .unwrap_or_default();
    
        if check_cycle(sheet, r, c) {
            if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].is_error = true;
            } else {
                sheet.cells[r][c].value = sheet.cells[r1][c1].value + sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            }
            recalculate(sheet, r, c);
        } else {
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
            *v = 0;
            return;
        }
    
        *v = 1;
    }
    
    pub fn additionwithvalues(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        v1: i32, v2: i32,
        v: &mut i32, recalc: &mut i32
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
    
    pub fn multiplicationofcellandvalue(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1: usize, c1: usize,
        val: i32,
        v: &mut i32, recalc: &mut i32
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
            let old_adj = sheet.cells[r][c].adj.clone();
            let old_radj = sheet.cells[r][c].radj.clone();
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            let mut root = BTreeSet::new();
            root = insert(root, r1, c1);
    
            sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
            sheet.cells[r][c].adj =root.clone();
            // .unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r1][c1].is_error {
                    sheet.cells[r][c].is_error = true;
                } else {
                    sheet.cells[r][c].value = val * sheet.cells[r1][c1].value;
                    sheet.cells[r][c].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r][c].adj = old_adj;
                sheet.cells[r][c].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
                delete_node(&mut sheet.cells[r1][c1].radj, r, c);
                *v = 0;
                return;
            }
    
            *v = 1;
        }
    }
    
    pub fn multiplicationwithcells(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1: usize, c1: usize,
        r2: usize, c2: usize,
        v: &mut i32, recalc: &mut i32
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
            let old_adj = sheet.cells[r][c].adj.clone();
            let old_radj = sheet.cells[r][c].radj.clone();
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            let mut root = BTreeSet::new();
            root = insert(root, r1, c1);
            root = insert(root, r2, c2);
    
            sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
            sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
            sheet.cells[r][c].adj =root.clone();;
            // .unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error {
                    sheet.cells[r][c].is_error = true;
                } else {
                    sheet.cells[r][c].value = sheet.cells[r1][c1].value * sheet.cells[r2][c2].value;
                    sheet.cells[r][c].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r][c].adj = old_adj;
                sheet.cells[r][c].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
                delete_node(&mut sheet.cells[r1][c1].radj, r, c);
                delete_node(&mut sheet.cells[r2][c2].radj, r, c);
                *v = 0;
                return;
            }
    
            *v = 1;
        }
    }
    
    pub fn multiplicationofvalueandcell(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        val: i32,
        r2: usize, c2: usize,
        v: &mut i32, recalc: &mut i32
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
            let old_adj = sheet.cells[r][c].adj.clone();
            let old_radj = sheet.cells[r][c].radj.clone();
            let root_depends_on = sheet.cells[r][c].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            let mut root = BTreeSet::new();
            root = insert(root, r2, c2);
    
            sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
            sheet.cells[r][c].adj =root.clone();
            // .unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r2][c2].is_error {
                    sheet.cells[r][c].is_error = true;
                } else {
                    sheet.cells[r][c].value = val * sheet.cells[r2][c2].value;
                    sheet.cells[r][c].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r][c].adj = old_adj;
                sheet.cells[r][c].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
                delete_node(&mut sheet.cells[r2][c2].radj, r, c);
                *v = 0;
                return;
            }
    
            *v = 1;
        }
    }
    
    pub fn multiplicationwithvalues(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        v1: i32, v2: i32,
        v: &mut i32, recalc: &mut i32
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
        // sheet: &mut Spreadsheet,
        // r: i32,
        // c: i32,
        // r1: i32,
        // c1: i32,
        // r2: i32,
        // c2: i32,
        // v: &mut i32,
        // recalc: &mut i32,
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1: usize, c1: usize,
        r2: usize, c2: usize,
        v: &mut i32, recalc: &mut i32
    ) {
        if *recalc == 1 {
            if sheet.cells[r1 as usize][c1 as usize].is_error || sheet.cells[r2 as usize][c2 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    sheet.cells[r1 as usize][c1 as usize].value - sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            *v = 1;
        } else {
            let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
            let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
            let root_depends_on = old_adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            // let mut root = None;
            // root = insert(root, r1, c1);
            // root = insert(root, r2, c2);
    
            let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set, r2,c2),
                None => insert(BTreeSet::new(), r2,c2),
            };
            root = Some(updated);
            let updated = match root {
                Some(set) => insert(set, r1,c1),
                None => insert(BTreeSet::new(), r1,c1),
            };
            root = Some(updated);
            sheet.cells[r1 as usize][c1 as usize].radj =
                insert(sheet.cells[r1 as usize][c1 as usize].radj.clone(), r, c);
            sheet.cells[r2 as usize][c2 as usize].radj =
                insert(sheet.cells[r2 as usize][c2 as usize].radj.clone(), r, c);
            sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r1 as usize][c1 as usize].is_error || sheet.cells[r2 as usize][c2 as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                } else {
                    sheet.cells[r as usize][c as usize].value =
                        sheet.cells[r1 as usize][c1 as usize].value - sheet.cells[r2 as usize][c2 as usize].value;
                    sheet.cells[r as usize][c as usize].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r as usize][c as usize].adj = old_adj;
                sheet.cells[r as usize][c as usize].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
                delete_node(&mut sheet.cells[r1 as usize][c1 as usize].radj, r, c);
                delete_node(&mut sheet.cells[r2 as usize][c2 as usize].radj, r, c);
                *v = 0;
                return;
            }
            *v = 1;
        }
    }
    
    pub fn subtractionwithvalues(
        
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        v1: i32, v2: i32,
        v: &mut i32, recalc: &mut i32
    ) {
        sheet.cells[r as usize][c as usize].value = v1 - v2;
        sheet.cells[r as usize][c as usize].is_error = false;
        *v = 1;
    
        if *recalc == 0 {
            let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            sheet.cells[r as usize][c as usize].adj =BTreeSet::new();
            recalculate(sheet, r, c);
            *v = 1;
        }
    }
    
    pub fn subtractionofcellandvalue(
        sheet: &mut Spreadsheet,
        r: usize,
        c: usize,
        r1:usize,
        c1: usize,
        val: i32,
        v: &mut i32,
        recalc: &mut i32,
    ) {
        if *recalc == 1 {
            if sheet.cells[r1 as usize][c1 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    sheet.cells[r1 as usize][c1 as usize].value - val;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            *v = 1;
        } else {
            let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
            let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
            let root_depends_on = old_adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            // let mut root = None;
            // root = insert(root, r1, c1);
            let mut root :Option<BTreeSet<(usize, usize)>> = None;
            
            
            let updated = match root {
                Some(set) => insert(set, r1,c1),
                None => insert(BTreeSet::new(), r1,c1),
            };
            root = Some(updated);
            sheet.cells[r1 as usize][c1 as usize].radj =
                insert(sheet.cells[r1 as usize][c1 as usize].radj.clone(), r, c);
            sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r1 as usize][c1 as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                } else {
                    sheet.cells[r as usize][c as usize].value =
                        sheet.cells[r1 as usize][c1 as usize].value - val;
                    sheet.cells[r as usize][c as usize].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r as usize][c as usize].adj = old_adj;
                sheet.cells[r as usize][c as usize].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
                delete_node(&mut sheet.cells[r1 as usize][c1 as usize].radj, r, c);
                *v = 0;
                return;
            }
            *v = 1;
        }
    }
    
    pub fn subtractionofvalueandcell(
        sheet: &mut Spreadsheet,
        r: usize,
        c: usize,
        val: i32,
        r2: usize,
        c2:usize,
        v: &mut i32,
        recalc: &mut i32,
    ) {
        if *recalc == 1 {
            if sheet.cells[r2 as usize][c2 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    val - sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            *v = 1;
        } else {
            let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
            let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
            let root_depends_on = old_adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
    
            let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set, r2,c2),
                None => insert(BTreeSet::new(), r2,c2),
            };
            root = Some(updated);
           
            sheet.cells[r2 as usize][c2 as usize].radj =
                insert(sheet.cells[r2 as usize][c2 as usize].radj.clone(), r, c);
            sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();
    
            if check_cycle(sheet, r, c) {
                if sheet.cells[r2 as usize][c2 as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                } else {
                    sheet.cells[r as usize][c as usize].value =
                        val - sheet.cells[r2 as usize][c2 as usize].value;
                    sheet.cells[r as usize][c as usize].is_error = false;
                }
                recalculate(sheet, r, c);
            } else {
                sheet.cells[r as usize][c as usize].adj = old_adj;
                sheet.cells[r as usize][c as usize].radj = old_radj;
                dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
                delete_node(&mut sheet.cells[r2 as usize][c2 as usize].radj, r, c);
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
        r: usize, c: usize,
        r1: usize, c1: usize,
        r2: usize, c2: usize,
        v: &mut i32, recalc: &mut i32
    ) {
        if *recalc == 1 {
            if sheet.cells[r2 as usize][c2 as usize].value == 0
                || sheet.cells[r1 as usize][c1 as usize].is_error
                || sheet.cells[r2 as usize][c2 as usize].is_error
            {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    sheet.cells[r1 as usize][c1 as usize].value / sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            *v = 1;
            return;
        }
    
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
    
        // let mut root = None;
        // root = insert(root, r1, c1);
        // root = insert(root, r2, c2);
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
        // root = insert(root, r2, c2);
        let updated = match root {
            Some(set) => insert(set, r2,c2),
            None => insert(BTreeSet::new(), r2,c2),
        };
        root = Some(updated);
        let updated = match root {
            Some(set) => insert(set, r1,c1),
            None => insert(BTreeSet::new(), r1,c1),
        };
        root = Some(updated);
        sheet.cells[r2 as usize][c2 as usize].radj = insert(
            sheet.cells[r2 as usize][c2 as usize].radj.clone(), r, c
        );
        sheet.cells[r1 as usize][c1 as usize].radj = insert(
            sheet.cells[r1 as usize][c1 as usize].radj.clone(), r, c
        );
    
        sheet.cells[r as usize][c as usize].adj =root.unwrap_or_default();
    
        if check_cycle(sheet, r, c) {
            if sheet.cells[r2 as usize][c2 as usize].value == 0
                || sheet.cells[r1 as usize][c1 as usize].is_error
                || sheet.cells[r2 as usize][c2 as usize].is_error
            {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    sheet.cells[r1 as usize][c1 as usize].value / sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            recalculate(sheet, r, c);
        } else {
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
            delete_node(&mut sheet.cells[r1 as usize][c1 as usize].radj, r, c);
            delete_node(&mut sheet.cells[r2 as usize][c2 as usize].radj, r, c);
            *v = 0;
            return;
        }
    
        *v = 1;
    }
    
    pub fn divisionofcellandvalue(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1: usize, c1: usize,
        val: i32,
        v: &mut i32,
        recalc: &mut i32
    ) {
        if *recalc == 1 {
            *v = 1;
            if val == 0 || sheet.cells[r1 as usize][c1 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    sheet.cells[r1 as usize][c1 as usize].value / val;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            return;
        }
    
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
    
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            
            let updated = match root {
                Some(set) => insert(set, r1,c1),
                None => insert(BTreeSet::new(), r1,c1),
            };
            root = Some(updated);
        sheet.cells[r1 as usize][c1 as usize].radj = insert(
            sheet.cells[r1 as usize][c1 as usize].radj.clone(), r, c
        );
        sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();
    
        if check_cycle(sheet, r, c) {
            if val == 0 || sheet.cells[r1 as usize][c1 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    sheet.cells[r1 as usize][c1 as usize].value / val;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            recalculate(sheet, r, c);
        } else {
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
            delete_node(&mut sheet.cells[r1 as usize][c1 as usize].radj, r, c);
            *v = 0;
            return;
        }
    
        *v = 1;
    }
    
    pub fn divisionofvalueandcell(
        sheet: &mut Spreadsheet,
        r: usize,c: usize,
        val: i32,
        r2: usize, c2: usize,
        v: &mut i32,
        recalc: &mut i32
    ) {
        if *recalc == 1 {
            *v = 1;
            if sheet.cells[r2 as usize][c2 as usize].value == 0
                || sheet.cells[r2 as usize][c2 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    val / sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            return;
        }
    
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
    
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set, r2,c2),
                None => insert(BTreeSet::new(), r2,c2),
            };
            root = Some(updated);
        
        sheet.cells[r2 as usize][c2 as usize].radj = insert(
            sheet.cells[r2 as usize][c2 as usize].radj.clone(), r, c
        );
        sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();
    
        if check_cycle(sheet, r, c) {
            if sheet.cells[r2 as usize][c2 as usize].value == 0
                || sheet.cells[r2 as usize][c2 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value =
                    val / sheet.cells[r2 as usize][c2 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            recalculate(sheet, r, c);
        } else {
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
            delete_node(&mut sheet.cells[r2 as usize][c2 as usize].radj, r, c);
            *v = 0;
            return;
        }
    
        *v = 1;
    }
    
    pub fn divisionwithvalues(
        
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        v1: i32, v2: i32,
        v: &mut i32, recalc: &mut i32
    ) {
        if v2 == 0 {
            sheet.cells[r as usize][c as usize].is_error = true;
        } else {
            sheet.cells[r as usize][c as usize].value = v1 / v2;
            sheet.cells[r as usize][c as usize].is_error = false;
        }
        *v = 1;
    
        if *recalc == 0 {
            let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
            dfs_remove_depend(sheet, &root_depends_on, r, c);
            sheet.cells[r as usize][c as usize].adj = BTreeSet::new();
            recalculate(sheet, r, c);
        }
    }
    
    pub fn assignvalue(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        val: i32,
        v: &mut i32,
        recalc: &mut i32
    ) {
        let cell = &mut sheet.cells[r as usize][c as usize];
        cell.value = val;
        cell.is_error = false;
    
        if *recalc == 0 {
            let depends_on = cell.adj.clone();
            dfs_remove_depend(sheet, &depends_on, r, c);
            cell.adj = BTreeSet::new();
            recalculate(sheet, r, c);
        }
    
        *v = 1;
    }
    
    pub fn assigncell(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1: usize, c1: usize,
        v: &mut i32,
        recalc: &mut i32
    ) {
        let target = &mut sheet.cells[r as usize][c as usize];
    
        if *recalc == 1 {
            let source = &sheet.cells[r1 as usize][c1 as usize];
            if source.is_error {
                target.is_error = true;
            } else {
                target.value = source.value;
                target.is_error = false;
            }
            *v = 1;
            return;
        }
    
        let old_adj = target.adj.clone();
        let old_radj = target.radj.clone();
    
        let depends_on = target.adj.clone();
        dfs_remove_depend(sheet, &depends_on, r, c);
    
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            
            let updated = match root {
                Some(set) => insert(set, r1,c1),
                None => insert(BTreeSet::new(), r1,c1),
            };
            root = Some(updated);
        sheet.cells[r1 as usize][c1 as usize].radj = insert(
            sheet.cells[r1 as usize][c1 as usize].radj.clone(), r, c
        );
        target.adj = root.unwrap_or_default();
    
        if check_cycle(sheet, r, c) {
            let source = &sheet.cells[r1 as usize][c1 as usize];
            if source.is_error {
                target.is_error = true;
            } else {
                target.value = source.value;
                target.is_error = false;
            }
            recalculate(sheet, r, c);
            *v = 1;
        } else {
            target.adj = old_adj;
            target.radj = old_radj;
            dfs_add_depend(sheet, &target.adj, r, c);
            delete_node(&mut sheet.cells[r1 as usize][c1 as usize].radj, r, c);
            *v = 0;
        }
    }

    pub fn minimum(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1:usize , c1:usize,
        r2: usize, c2: usize,
        v: &mut i32,
        recalc: &mut i32
    ) {
        if r1 > r2 || c1 > c2 {
            *v = 0;
            return;
        }
    
        let target = &mut sheet.cells[r as usize][c as usize];
    
        // ========== Recalculation Mode ==========
        if *recalc == 1 {
            let mut err = false;
            let mut min_val = i32::MAX;
    
            for i in r1..=r2 {
                for j in c1..=c2 {
                    let cell = &sheet.cells[i as usize][j as usize];
                    if cell.is_error {
                        target.is_error = true;
                        *v = 1;
                        return;
                    }
                    min_val = min_val.min(cell.value);
                }
            }
    
            target.value = min_val;
            target.is_error = false;
            *v = 1;
            return;
        }
    
        // ========== Assignment Mode ==========
        let prev_val = target.value;
        let old_adj = target.adj.clone();
        let old_radj = target.radj.clone();
        dfs_remove_depend(sheet, &target.adj, r, c);
    
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
           
        let mut err = false;
        let mut min_val = i32::MAX;
    
        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    err = true;
                }
                if !err {
                    min_val = min_val.min(cell.value);
                }
    
                // root = insert(root, i, j);
                let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set, i,j),
                None => insert(BTreeSet::new(), i,j),
            };
            root = Some(updated);
            
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c
                );
            }
        }
    
        target.adj = root.unwrap_or_default();
    
        if !check_cycle(sheet, r, c) {
            // Cycle detected — rollback
            target.value = prev_val;
            target.adj = old_adj;
            target.radj = old_radj;
            dfs_add_depend(sheet, &target.adj, r, c);
    
            for i in r1..=r2 {
                for j in c1..=c2 {
                    delete_node(&mut sheet.cells[i as usize][j as usize].radj, r, c);
                }
            }
    
            *v = 0;
            return;
        }
    
        // No cycle — update value or mark error
        if err {
            target.is_error = true;
        } else {
            target.value = min_val;
            target.is_error = false;
        }
    
        *v = 1;
    }

    pub fn maximum(
        
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1:usize , c1:usize,
        r2: usize, c2: usize,
        v: &mut i32,
        recalc: &mut i32
    ) {
        if r1 > r2 || c1 > c2 {
            *v = 0;
            return;
        }
    
        let target = &mut sheet.cells[r as usize][c as usize];
    
        if *recalc == 1 {
            let mut err = false;
            let mut max_val = i32::MIN;
    
            for i in r1..=r2 {
                for j in c1..=c2 {
                    let cell = &sheet.cells[i as usize][j as usize];
                    if cell.is_error {
                        target.is_error = true;
                        *v = 1;
                        return;
                    }
                    max_val = max_val.max(cell.value);
                }
            }
    
            target.value = max_val;
            target.is_error = false;
            *v = 1;
            return;
        }
    
        let prev_val = target.value;
        let old_adj = target.adj.clone();
        let old_radj = target.radj.clone();
        dfs_remove_depend(sheet, &target.adj, r, c);
    
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
        // root = insert(root, r2, c2);
        
        let mut err = false;
        let mut max_val = i32::MIN;
    
        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    err = true;
                }
                if !err {
                    max_val = max_val.max(cell.value);
                }
                // root = insert(root, i, j);
                // let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set,i,j),
                None => insert(BTreeSet::new(), i,j),
            };
            root = Some(updated);
            
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c,
                );
            }
        }
    
        target.adj = root.unwrap_or_default();
    
        if !check_cycle(sheet, r, c) {
            target.value = prev_val;
            target.adj = old_adj.clone();
            target.radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
    
            for i in r1..=r2 {
                for j in c1..=c2 {
                    delete_node(&mut sheet.cells[i as usize][j as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }
    
        if err {
            target.is_error = true;
        } else {
            target.value = max_val;
            target.is_error = false;
        }
    
        recalculate(sheet, r, c);
        *v = 1;
    }
    
    pub fn summation(
        sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1:usize , c1:usize,
        r2: usize, c2: usize,
        v: &mut i32,
        recalc: &mut i32
    ) {
        if r1 > r2 || c1 > c2 {
            *v = 0;
            return;
        }
    
        let target = &mut sheet.cells[r as usize][c as usize];
    
        if *recalc == 1 {
            let mut err = false;
            let mut total: i64 = 0;
    
            for i in r1..=r2 {
                for j in c1..=c2 {
                    let cell = &sheet.cells[i as usize][j as usize];
                    if cell.is_error {
                        target.is_error = true;
                        *v = 1;
                        return;
                    }
                    total += cell.value as i64;
                }
            }
    
            target.value = total as i32;
            target.is_error = false;
            *v = 1;
            return;
        }
    
        let prev_val = target.value;
        let old_adj = target.adj.clone();
        let old_radj = target.radj.clone();
        dfs_remove_depend(sheet, &target.adj, r, c);
    
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
            // root = insert(root, r2, c2);
           
        let mut err = false;
        let mut total: i64 = 0;
    
        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    err = true;
                }
                if !err {
                    total += cell.value as i64;
                }
                // root = insert(root, i, j);
                let updated = match root {
                    Some(set) => insert(set,i,j),
                    None => insert(BTreeSet::new(), i,j),
                };
                root = Some(updated);
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c,
                );
            }
        }
    
        target.adj = root.unwrap_or_default();
    
        if !check_cycle(sheet, r, c) {
            target.value = prev_val;
            target.adj = old_adj.clone();
            target.radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
    
            for i in r1..=r2 {
                for j in c1..=c2 {
                    delete_node(&mut sheet.cells[i as usize][j as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }
    
        if err {
            target.is_error = true;
        } else {
            target.value = total as i32;
            target.is_error = false;
        }
    
        recalculate(sheet, r, c);
        *v = 1;
    }

    use std::thread::sleep;
use std::time::Duration;

pub fn sleep_cell(
    sheet: &mut Spreadsheet,
    r: usize,
    c: usize,
    r1: usize,
    c1: usize,
    val: i32,
    v: &mut i32,
    _recalc: &mut i32,
) {
    if r1 == 0 {
        sleep(Duration::from_millis(val as u64));
        sheet.cells[r as usize][c as usize].value = val;
        *v = 1;
        return;
    } else {
        if !sheet.cells[r1 as usize][c1 as usize].is_error {
            let sleep_val = sheet.cells[r1 as usize][c1 as usize].value;
            sleep(Duration::from_millis(sleep_val as u64));
            sheet.cells[r as usize][c as usize].value = sleep_val;
        } else {
            sheet.cells[r as usize][c as usize].is_error = true;
        }
        *v = 1;
        return;
    }
}

pub fn average(
    sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1:usize , c1:usize,
        r2: usize, c2: usize,
        v: &mut i32,
        recalc: &mut i32
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 0 {
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root:Option<BTreeSet<(usize,usize)>> = None;
        let mut err = false;
        let mut req: i64 = 0;
        let mut count = 0;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    err = true;
                } else {
                    req += cell.value as i64;
                }
              
            
            let updated = match root {
                Some(set) => insert(set,i,j),
                None => insert(BTreeSet::new(),i,j),
            };
            root = Some(updated);
            
                sheet.cells[i as usize][j as usize].radj =
                    insert(sheet.cells[i as usize][j as usize].radj.clone(), r, c);
                count += 1;
            }
        }

        sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();

        let has_cycle = check_cycle(sheet, r, c);
        if !has_cycle || count == 0 {
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj.clone();
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }

        if !err {
            sheet.cells[r as usize][c as usize].value = (req / count as i64) as i32;
            sheet.cells[r as usize][c as usize].is_error = false;
        } else {
            sheet.cells[r as usize][c as usize].is_error = true;
        }
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        let mut req: i64 = 0;
        let mut count = 0;
        let mut err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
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

        sheet.cells[r as usize][c as usize].value = (req / count as i64) as i32;
        sheet.cells[r as usize][c as usize].is_error = false;
        *v = 1;
    }
}

pub fn stdev(
    sheet: &mut Spreadsheet,
        r: usize, c: usize,
        r1:usize , c1:usize,
        r2: usize, c2: usize,
        v: &mut i32,
        recalc: &mut i32
) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    let mut sum = 0.0;
    let mut sum_sq = 0.0;
    let mut count = 0;

    if *recalc == 0 {
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        // let mut root = None;
        let mut root :Option<BTreeSet<(usize, usize)>> = None;
            
        // root = Some(updated);
        let mut err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    err = true;
                } else {
                    let val = cell.value as f64;
                    sum += val;
                    sum_sq += val * val;
                }
                // root = insert(root, i, j);
                
            // root = insert(root, r2, c2);
            let updated = match root {
                Some(set) => insert(set,i,j),
                None => insert(BTreeSet::new(), i,j),
            };
            root = Some(updated);
            
                sheet.cells[i as usize][j as usize].radj =
                    insert(sheet.cells[i as usize][j as usize].radj.clone(), r, c);
                count += 1;
            }
        }

        sheet.cells[r as usize][c as usize].adj = root.unwrap_or_default();

        let has_cycle = check_cycle(sheet, r, c);
        if !has_cycle || count < 2 {
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj.clone();
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }

        if !err {
            let mean = sum / count as f64;
            let variance = (sum_sq / count as f64) - (mean * mean);
            let std_dev = variance.sqrt();
            sheet.cells[r as usize][c as usize].value = std_dev.round() as i32;
            sheet.cells[r as usize][c as usize].is_error = false;
        } else {
            sheet.cells[r as usize][c as usize].is_error = true;
        }
        recalculate(sheet, r, c);
        *v = 1;
    } else {
        let mut err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                let cell = &sheet.cells[i as usize][j as usize];
                if cell.is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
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
        sheet.cells[r as usize][c as usize].value = std_dev.round() as i32;
        sheet.cells[r as usize][c as usize].is_error = false;
        *v = 1;
    }
}

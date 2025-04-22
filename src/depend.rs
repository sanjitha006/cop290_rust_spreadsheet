use std::collections::{HashMap, HashSet};

use crate::expression::calc;
use crate::spreadsheet::Spreadsheet;

pub fn dfs_remove_depend(sheet: &mut Spreadsheet, row: usize, col: usize) {
    let adj_list = get_adj_list(sheet, row, col);

    for (dep_row, dep_col) in adj_list {
        if let Some(deps) = sheet.dependencies.get_mut(&(dep_row, dep_col)) {
            deps.remove(&(row, col));
            if deps.is_empty() {
                sheet.dependencies.remove(&(dep_row, dep_col));
            }
        }
    }
    sheet.formulas.remove(&(row, col));
}

pub fn dfs_recalc(
    sheet: &Spreadsheet,
    r: usize,
    c: usize,
    mark: &mut HashSet<(usize, usize)>, // Update mark to HashSet
    stack: &mut Vec<(usize, usize)>,
) {
    if mark.contains(&(r, c)) {
        return;
    }

    if let Some(deps) = sheet.dependencies.get(&(r, c)) {
        for &(r1, c1) in deps.keys() {
            dfs_recalc(sheet, r1, c1, mark, stack);
        }
    }

    mark.insert((r, c)); // Mark the cell as visited
    stack.push((r, c));
}

pub fn dfs_check(
    sheet: &Spreadsheet,
    mark: &mut HashSet<(usize, usize)>,
    r: usize,
    c: usize,
) -> bool {
    if mark.contains(&(r, c)) {
        return false;
    }

    mark.insert((r, c));
    let adj_list = get_adj_list(sheet, r, c); // Dynamically get adjacency list
    for &(r1, c1) in &adj_list {
        if !dfs_check(sheet, mark, r1, c1) {
            return false;
        }
    }

    mark.remove(&(r, c));
    true
}

// Function to dynamically get the adjacency list based on the formula
pub fn get_adj_list(sheet: &Spreadsheet, row: usize, col: usize) -> Vec<(usize, usize)> {
    let mut adj = vec![];

    if let Some(&(a, (b, c), (d, e))) = sheet.formulas.get(&(row, col)) {
        match a {
            1 => {
                adj.push((b as usize, c));
            }
            3..=7 => {
                let x = b as usize;
                let y = c;
                let x1 = d as usize;
                let y1 = e;
                for i in x..=x1 {
                    for j in y..=y1 {
                        adj.push((i, j));
                    }
                }
            }
            8 => {
                if d < 0 {
                    adj.push((b as usize, c));
                }
            }
            10 | 14 | 18 | 22 => {
                adj.push((d as usize, e));
            }
            11 | 15 | 19 | 23 => {
                adj.push((b as usize, c));
            }
            12 | 16 | 20 | 24 => {
                adj.push((b as usize, c));
                adj.push((d as usize, e));
            }
            _ => {
                return adj;
            }
        }
    }
    adj
}

pub fn dfs_check_1(
    sheet: &Spreadsheet,
    mark: &mut HashSet<(usize, usize)>,
    r: usize,
    c: usize,
    root: &HashMap<(usize, usize), ()>,
) -> bool {
    if mark.contains(&(r, c)) {
        return false;
    }

    mark.insert((r, c));
    for &(r1, c1) in root.keys() {
        if !dfs_check(sheet, mark, r1, c1) {
            return false;
        }
    }

    mark.remove(&(r, c));
    true
}

// Optimize dependency check functions
pub fn check_cycle(
    sheet: &Spreadsheet,
    row: usize,
    col: usize,
    deps: &HashMap<(usize, usize), ()>,
) -> bool {
    let mut mark = HashSet::new();
    dfs_check_1(sheet, &mut mark, row, col, deps)
}

pub fn inorder(
    sheet: &Spreadsheet,
    dependencies: &HashMap<(usize, usize), ()>,
    mark: &mut HashSet<(usize, usize)>, // Update mark to HashSet
    stack: &mut Vec<(usize, usize)>,
) {
    for &(r, c) in dependencies.keys() {
        dfs_recalc(sheet, r, c, mark, stack);
    }
}

pub fn recalculate(sheet: &mut Spreadsheet, row: usize, col: usize) {
    let mut recalc= HashSet::new(); // Use HashSet instead of Vec<Vec<bool>>

    if let Some(deps) = sheet.dependencies.get(&(row, col)) {
        let mut mark = HashSet::new(); // Use HashSet instead of Vec<Vec<bool>>
        let mut stack = Vec::new();
        let mut v: i32 = 1;
        inorder(sheet, deps, &mut mark, &mut stack);

        while let Some((r, c)) = stack.pop() {
            calc(sheet, r, c, &mut v, &mut 1);
            recalc.insert((r, c)); // Add to recal set
        }
    }
    recalc.insert((row, col));
    sheet.recalcs=recalc;
}

#[cfg(feature = "modee")]

pub fn check_and_print_cycle(sheet: &Spreadsheet, r1: usize, c1: usize, r2: usize, c2: usize) {
    let mut mark = HashSet::new(); // To track visited nodes
    let mut path = Vec::new(); // To track the current path
    if dfs_check_reach(sheet, &mut mark, &mut path, r2-1, c2-1, r1-1, c1-1) {
        println!("Path found from ({}, {}) to ({}, {}): {:?}", r2, c2, r1, c1, path);
    } else {
        println!("No path found from ({}, {}) to ({}, {}).", r2, c2, r1, c1);
    }
}
#[cfg(feature = "modee")]
// Helper function to perform DFS and check if (r1, c1) is reachable from (r2, c2)
fn dfs_check_reach(
    sheet: &Spreadsheet,
    mark: &mut HashSet<(usize, usize)>,
    path: &mut Vec<(usize, usize)>,
    r: usize,
    c: usize,
    target_r: usize,
    target_c: usize,
) -> bool {
    if (r, c) == (target_r, target_c) {
        path.push((r+1, c+1)); // Add the target to the path
        return true; // Target reached
    }
    mark.insert((r, c)); // Mark the current cell as visited
    path.push((r+1, c+1)); // Add the current cell to the path
        let adj_list = get_adj_list(sheet, r, c); // Dynamically get adjacency list
        for &(r1, c1) in &adj_list {
            // println!("Checking ({}, {})", r1, c1);
                if dfs_check_reach(sheet, mark, path, r1, c1, target_r, target_c) {
                    return true; // Target found in the recursive call
                }
        }

    path.pop(); // Backtrack
    false
}
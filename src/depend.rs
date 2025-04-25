//! Dependency management and recalculation logic for the spreadsheet engine.
//!
//! This module handles graph traversal operations like dependency removal, recalculation,
//! cycle detection, and dependency tracking, using DFS and adjacency lists.

use std::collections::{HashMap, HashSet};

use crate::expression::calc;
use crate::spreadsheet::Spreadsheet;

/// Removes the dependencies of a formula at the given cell (row, col) using DFS.
pub fn dfs_remove_depend(sheet: &mut Spreadsheet, row: usize, col: usize) {
    let adj_list = get_adj_list(sheet, row, col);

    for (dep_row, dep_col) in adj_list {
        if let Some(deps) = sheet.dependencies.get_mut(&(dep_row, dep_col)) {
            deps.remove(&(row, col));
            // if deps.is_empty() {
            //     sheet.dependencies.remove(&(dep_row, dep_col));
            // }CHECK THE TIME CHANGE BCZ OF THIS 
        }
    }
    // sheet.formulas.remove(&(row, col));
}

/// Performs DFS to compute recalculation of dependencies of cell (r,c) starting from cell (r, c).
///
/// Marks visited cells and pushes them onto the stack in post-order.
pub fn dfs_recalc(
    sheet: &Spreadsheet,
    r: usize,
    c: usize,
    mark: &mut HashSet<(usize, usize)>,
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

    mark.insert((r, c));
    stack.push((r, c));
}

/// DFS check to detect cycles in the dependency graph starting at (r, c).
///
/// Returns `true` if no cycle is detected.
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
    let adj_list = get_adj_list(sheet, r, c);
    for &(r1, c1) in &adj_list {
        if !dfs_check(sheet, mark, r1, c1) {
            return false;
        }
    }

    mark.remove(&(r, c));
    true
}

/// Constructs the adjacency list for a cell based on the stored formula.
pub fn get_adj_list(sheet: &Spreadsheet, row: usize, col: usize) -> Vec<(usize, usize)> {
    let mut adj = vec![];

    if let Some(&(a, (b, c), (d, e))) = sheet.formulas.get(&(row, col)) {
        match a {
            1 => adj.push((b as usize, c)),
            3..=7 => {
                for i in b as usize..=d as usize {
                    for j in c..=e {
                        adj.push((i, j));
                    }
                }
            }
            8 => {
                if d < 0 {
                    adj.push((b as usize, c));
                }
            }
            10 | 14 | 18 | 22 => adj.push((d as usize, e)),
            11 | 15 | 19 | 23 => adj.push((b as usize, c)),
            12 | 16 | 20 | 24 => {
                adj.push((b as usize, c));
                adj.push((d as usize, e));
            }
            _ => {}
        }
    }

    adj
}

/// DFS variant used in cycle detection, traversing a custom `root` dependency list.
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

/// Top-level check for detecting cycles in the dependency graph of a formula.
pub fn check_cycle(
    sheet: &Spreadsheet,
    row: usize,
    col: usize,
    deps: &HashMap<(usize, usize), ()>,
) -> bool {
    let mut mark = HashSet::new();
    dfs_check_1(sheet, &mut mark, row, col, deps)
}

/// Computes the correct order for recalculating cells by traversing the dependency graph.
pub fn inorder(
    sheet: &Spreadsheet,
    dependencies: &HashMap<(usize, usize), ()>,
    mark: &mut HashSet<(usize, usize)>,
    stack: &mut Vec<(usize, usize)>,
) {
    for &(r, c) in dependencies.keys() {
        dfs_recalc(sheet, r, c, mark, stack);
    }
}

/// Recalculates the values of a formula cell and its dependencies in topological order.
pub fn recalculate(sheet: &mut Spreadsheet, row: usize, col: usize) {
    let mut recalc = HashSet::new();

    if let Some(deps) = sheet.dependencies.get(&(row, col)) {
        let mut mark = HashSet::new();
        let mut stack = Vec::new();
        let mut v: i32 = 1;
        inorder(sheet, deps, &mut mark, &mut stack);

        while let Some((r, c)) = stack.pop() {
            calc(sheet, r, c, &mut v, &mut 1);
            recalc.insert((r, c));
        }
    }
    recalc.insert((row, col));
    sheet.recalcs = recalc;
}

#[cfg(feature = "modee")]
/// Debugging function to check and print if a path (dependency) exists between two cells.
pub fn check_and_print_cycle(sheet: &Spreadsheet, r1: usize, c1: usize, r2: usize, c2: usize) {
    let mut mark = HashSet::new();
    let mut path = Vec::new();
    if dfs_check_reach(sheet, &mut mark, &mut path, r2 - 1, c2 - 1, r1 - 1, c1 - 1) {
        println!(
            "Path found from ({}, {}) to ({}, {}): {:?}",
            r2, c2, r1, c1, path
        );
    } else {
        println!("No path found from ({}, {}) to ({}, {}).", r2, c2, r1, c1);
    }
}

#[cfg(feature = "modee")]
/// Internal DFS function to find a path between two cells in the dependency graph.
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
        path.push((r + 1, c + 1));
        return true;
    }
    mark.insert((r, c));
    path.push((r + 1, c + 1));
    let adj_list = get_adj_list(sheet, r, c);
    for &(r1, c1) in &adj_list {
        if dfs_check_reach(sheet, mark, path, r1, c1, target_r, target_c) {
            return true;
        }
    }

    path.pop();
    false
}

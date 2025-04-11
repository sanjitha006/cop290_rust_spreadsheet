// use std::collections::BTreeSet;
// use std::io::{self, Write};

// fn dfs_add_depend(sheet: &mut Spreadsheet, dependents: &BTreeSet<(usize, usize)>, r: usize, c: usize) {
//     for &(r1, c1) in dependents {
//         sheet.cells[r1][c1].radj.insert((r, c));
//     }
// }
// fn dfs_remove_depend(sheet: &mut Spreadsheet, dependents: &BTreeSet<(usize, usize)>, r: usize, c: usize) {
//     for &(r1, c1) in dependents {
//         sheet.cells[r1][c1].radj.remove(&(r, c));
//     }
// }
// fn dfs_recalc(
//     sheet: &Spreadsheet,
//     r: usize,
//     c: usize,
//     mark: &mut Vec<Vec<bool>>,
//     stack: &mut Vec<(usize, usize)>,
// ) {
//     if mark[r][c] {
//         return;
//     }

//     for &(r1, c1) in &sheet.cells[r][c].radj {
//         dfs_recalc(sheet, r1, c1, mark, stack);
//     }

//     mark[r][c] = true;
//     stack.push((r, c));
// }
// fn dfs_check(sheet: &Spreadsheet, mark: &mut Vec<Vec<bool>>, r: usize, c: usize) -> bool {
//     if mark[r][c] {
//         return false;
//     }

//     mark[r][c] = true;
//     for &(r1, c1) in &sheet.cells[r][c].adj {
//         if !dfs_check(sheet, mark, r1, c1) {
//             return false;
//         }
//     }

//     mark[r][c] = false;
//     true
// }
// fn check_cycle(sheet: &Spreadsheet, r: usize, c: usize) -> bool {
//     let mut mark = vec![vec![false; sheet.cols]; sheet.rows];
//     dfs_check(sheet, &mut mark, r, c)
// }
// fn inorder(sheet: &Spreadsheet, dependents: &BTreeSet<(usize, usize)>, mark: &mut Vec<Vec<bool>>, stack: &mut Vec<(usize, usize)>) {
//     for &(r, c) in dependents {
//         dfs_recalc(sheet, r, c, mark, stack);
//     }
// }
// fn recalculate(sheet: &mut Spreadsheet, r: usize, c: usize) {
//     let mut mark = vec![vec![false; sheet.cols]; sheet.rows];
//     let mut stack = Vec::new();

//     let dependents = &sheet.cells[r][c].radj;
//     inorder(sheet, dependents, &mut mark, &mut stack);

//     while let Some((row, col)) = stack.pop() {
//         calc(sheet, row, col);
//     }
// }
// fn calc(sheet: &mut Spreadsheet, r: usize, c: usize) {
//     // Evaluate the cell based on its formula
//     println!("Recalculating cell ({}, {})", r, c);
// }
use std::collections::BTreeSet;

use crate::spreadsheet::Spreadsheet; // fixed scope issue
use crate::expression::calc; // fixed scope issue
pub fn insert(mut set: BTreeSet<(usize, usize)>, r: usize, c: usize) -> BTreeSet<(usize, usize)> {
    set.insert((r, c));
    set
}

pub fn delete_node(set: &mut BTreeSet<(usize, usize)>, r: usize, c: usize) {
    set.remove(&(r, c));
}

pub fn dfs_add_depend(sheet: &mut Spreadsheet, dependents: &BTreeSet<(usize, usize)>, r: usize, c: usize) {
    for &(r1, c1) in dependents {
        sheet.cells[r1][c1].radj.insert((r, c));
    }
}

pub fn dfs_remove_depend(sheet: &mut Spreadsheet, dependents: &BTreeSet<(usize, usize)>, r: usize, c: usize) {
    for &(r1, c1) in dependents {
        sheet.cells[r1][c1].radj.remove(&(r, c));
    }
}

pub fn dfs_recalc(
    sheet: &Spreadsheet,
    r: usize,
    c: usize,
    mark: &mut Vec<Vec<bool>>,
    stack: &mut Vec<(usize, usize)>,
) {
    if mark[r][c] {
        return;
    }

    for &(r1, c1) in &sheet.cells[r][c].radj {
        dfs_recalc(sheet, r1, c1, mark, stack);
    }

    mark[r][c] = true;
    stack.push((r, c));
}

pub fn dfs_check(sheet: &Spreadsheet, mark: &mut Vec<Vec<bool>>, r: usize, c: usize) -> bool {
    if mark[r][c] {
        return false;
    }

    mark[r][c] = true;
    for &(r1, c1) in &sheet.cells[r][c].adj {
        if !dfs_check(sheet, mark, r1, c1) {
            return false;
        }
    }

    mark[r][c] = false;
    true
}   

pub fn check_cycle(sheet: &Spreadsheet, r: usize, c: usize) -> bool {
    let mut mark = vec![vec![false; sheet.cols]; sheet.rows];
    dfs_check(sheet, &mut mark, r, c)
}

pub fn inorder(
    sheet: &Spreadsheet,
    dependents: &BTreeSet<(usize, usize)>,
    mark: &mut Vec<Vec<bool>>,
    stack: &mut Vec<(usize, usize)>,
) {
    for &(r, c) in dependents {
        dfs_recalc(sheet, r, c, mark, stack);
    }
}

pub fn recalculate(sheet: &mut Spreadsheet, r: usize, c: usize) {
    let mut mark = vec![vec![false; sheet.cols]; sheet.rows];
    let mut stack = Vec::new();
    let mut v:i32=1;
    let dependents = &sheet.cells[r][c].radj;
    inorder(sheet, dependents, &mut mark, &mut stack);

    while let Some((row, col)) = stack.pop() {
        calc(sheet, row, col,&mut v,&mut 1);
    }
}

// pub fn calc(sheet: &mut Spreadsheet, r: usize, c: usize) {
//     println!("Recalculating cell ({}, {})", r, c);
// }

#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::spreadsheet::{Spreadsheet, Cell};
    use cop290_rust_spreadsheet::expression::*;
    use cop290_rust_spreadsheet::formula_1::*;
    use cop290_rust_spreadsheet::depend::*;
    use std::collections::HashMap;
    use std::collections::HashSet;

    fn create_test_spreadsheet(rows: usize, cols: usize) -> Spreadsheet {
        Spreadsheet {
            output_enabled: true,
            scroll_col: 0,
            scroll_row: 0,
            cols,
            rows,
            cells: vec![vec![Cell::new(); cols]; rows],
           
            formulas:HashMap::new(),
            // with_capacity(estimated_formulas);
    
            // let estimated_deps = estimated_formulas * 2; // Average 2 dependencies per formula
            dependencies: HashMap::new(),
            recalcs: HashSet::new(),
        }
    }

    #[test]
fn test_formula_evaluation() {
    let mut sheet = create_test_spreadsheet(5, 5);
    let mut v = 0;
    let mut recalc = 0;

    // Setup test values in column A
    sheet.cells[1][0].value = 20;  // A2
    sheet.cells[2][0].value = 10;  // A3
    sheet.cells[3][0].value = 5;   // A4
    sheet.cells[4][0].value = 2;   // A5

    // Test direct cell references
    call_by_formulae(&mut sheet, "A2", &mut v, &mut recalc, &2, &2);
    assert_eq!(sheet.cells[1][1].value, 20);

    // Test direct numbers
    call_by_formulae(&mut sheet, "100", &mut v, &mut recalc, &2, &3);
    assert_eq!(sheet.cells[1][2].value, 100);

    // Test basic arithmetic with cells
    call_by_formulae(&mut sheet, "A2+A3", &mut v, &mut recalc, &2, &4);
    assert_eq!(sheet.cells[1][3].value, 30);  // 20 + 10

    call_by_formulae(&mut sheet, "A3-A4", &mut v, &mut recalc, &2, &5);
    assert_eq!(sheet.cells[1][4].value, 5);   // 10 - 5

    call_by_formulae(&mut sheet, "A2*A4", &mut v, &mut recalc, &3, &2);
    assert_eq!(sheet.cells[2][1].value, 100); // 20 * 5

    call_by_formulae(&mut sheet, "A3/A5", &mut v, &mut recalc, &3, &3);
    assert_eq!(sheet.cells[2][2].value, 5);   // 10 / 2

    // Test arithmetic with numbers
    call_by_formulae(&mut sheet, "50+A2", &mut v, &mut recalc, &3, &4);
    assert_eq!(sheet.cells[2][3].value, 70);  // 50 + 20

    call_by_formulae(&mut sheet, "100-A3", &mut v, &mut recalc, &3, &5);
    assert_eq!(sheet.cells[2][4].value, 90);  // 100 - 10
    call_by_formulae(&mut sheet, "5*A2", &mut v, &mut recalc, &3, &4);
    assert_eq!(sheet.cells[2][3].value, 100);  // 50 + 20

    call_by_formulae(&mut sheet, "100/A3", &mut v, &mut recalc, &3, &5);
    assert_eq!(sheet.cells[2][4].value, 10);  // 100 - 10
    call_by_formulae(&mut sheet, "A4*10", &mut v, &mut recalc, &4, &2);
    assert_eq!(sheet.cells[3][1].value, 50);  // 5 * 10

    call_by_formulae(&mut sheet, "A2/4", &mut v, &mut recalc, &4, &3);
    assert_eq!(sheet.cells[3][2].value, 5);   // 20 / 4
    call_by_formulae(&mut sheet, "A4+10", &mut v, &mut recalc, &4, &2);
    assert_eq!(sheet.cells[3][1].value, 15);  // 5 * 10

    call_by_formulae(&mut sheet, "A2-4", &mut v, &mut recalc, &4, &3);
    assert_eq!(sheet.cells[3][2].value, 16);   // 20 / 4
    call_by_formulae(&mut sheet, "2*10", &mut v, &mut recalc, &4, &2);
    assert_eq!(sheet.cells[3][1].value, 20);  // 5 * 10

    call_by_formulae(&mut sheet, "8/4", &mut v, &mut recalc, &4, &3);
    assert_eq!(sheet.cells[3][2].value, 2);   // 20 / 4
    call_by_formulae(&mut sheet, "5+10", &mut v, &mut recalc, &4, &2);
    assert_eq!(sheet.cells[3][1].value, 15);  // 5 * 10

    call_by_formulae(&mut sheet, "20-4", &mut v, &mut recalc, &4, &3);
    assert_eq!(sheet.cells[3][2].value, 16);   // 20 / 4

}

    #[test]
    fn test_range_functions() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Setup values
        sheet.cells[1][0].value = 10;  // A2
        sheet.cells[2][0].value = 20;  // A3
        sheet.cells[3][0].value = 30;  // A4
        sheet.cells[4][0].value = 40;  // A5

        // Test functions
        call_by_formulae(&mut sheet, "SUM(A2:A5)", &mut v, &mut recalc, &2, &2);
        assert_eq!(sheet.cells[1][1].value, 100);

        call_by_formulae(&mut sheet, "AVG(A2:A5)", &mut v, &mut recalc, &2, &3);
        assert_eq!(sheet.cells[1][2].value, 25);

        call_by_formulae(&mut sheet, "MIN(A2:A5)", &mut v, &mut recalc, &2, &4);
        assert_eq!(sheet.cells[1][3].value, 10);

        call_by_formulae(&mut sheet, "MAX(A2:A5)", &mut v, &mut recalc, &3, &2);
        assert_eq!(sheet.cells[2][1].value, 40);
 // Standard deviation of [10, 20, 30, 40]
    }

    #[test]
    fn test_error_handling() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Division by zero
        call_by_formulae(&mut sheet, "A2/0", &mut v, &mut recalc, &1, &1);
        assert!(sheet.cells[0][0].is_error);
    }
    #[test]
fn test_find_r_c() {
    let sheet = create_test_spreadsheet(10, 26); // Large enough for A-Z columns
    // Test valid cell references
    assert_eq!(find_r_c(0, "A1", sheet.rows, sheet.cols), Some((1, 1, 2)));
    assert_eq!(find_r_c(0, "B2", sheet.rows, sheet.cols), Some((2, 2, 2)));
    assert_eq!(find_r_c(0, "Z10", sheet.rows, sheet.cols), Some((10, 26, 3)));
    
    // Test multi-letter columns
    assert_eq!(find_r_c(0, "AA1", sheet.rows, sheet.cols), None); // Beyond sheet bounds
    
    // Test invalid inputs
    assert_eq!(find_r_c(0, "", sheet.rows, sheet.cols), None);
    assert_eq!(find_r_c(0, "A", sheet.rows, sheet.cols), None);
    assert_eq!(find_r_c(0, "1", sheet.rows, sheet.cols), None);
    assert_eq!(find_r_c(0, "A0", sheet.rows, sheet.cols), None);
    assert_eq!(find_r_c(0, "A11", sheet.rows, sheet.cols), None); // Beyond row bounds
    
    // Test different starting indices
    assert_eq!(find_r_c(1, "B3", sheet.rows, sheet.cols), None);
    
    // Test with special characters
    assert_eq!(find_r_c(0, "A#1", sheet.rows, sheet.cols), None);
    assert_eq!(find_r_c(0, "#A1", sheet.rows, sheet.cols), None);
}
}
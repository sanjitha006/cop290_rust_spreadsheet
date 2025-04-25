#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::expression::*;
    use cop290_rust_spreadsheet::spreadsheet::{Cell, Spreadsheet};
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

            formulas: HashMap::new(),
            // with_capacity(estimated_formulas);

            // let estimated_deps = estimated_formulas * 2; // Average 2 dependencies per formula
            dependencies: HashMap::new(),
            recalcs: HashSet::new(),
        }
    }

    #[test]
    fn test_formula_evaluation() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 1;
        let mut recalc = 0;

        // Setup test values in column A
        sheet.cells[1][0].value = 20; // A2
        sheet.cells[2][0].value = 10; // A3
        sheet.cells[3][0].value = 5; // A4
        sheet.cells[4][0].value = 2; // A5

        // Test direct cell references
        call_by_formulae(&mut sheet, "A2", &mut v, &mut recalc, &2, &2);
        assert_eq!(sheet.cells[1][1].value, 20);

        // Test direct numbers
        call_by_formulae(&mut sheet, "-100", &mut v, &mut recalc, &2, &3);
        assert_eq!(sheet.cells[1][2].value, -100);

        call_by_formulae(&mut sheet, "100", &mut v, &mut recalc, &2, &3);
        assert_eq!(sheet.cells[1][2].value, 100);

        // Test basic arithmetic with cells
        call_by_formulae(&mut sheet, "A2+A3", &mut v, &mut recalc, &2, &4);
        assert_eq!(sheet.cells[1][3].value, 30); // 20 + 10

        call_by_formulae(&mut sheet, "A3-A4", &mut v, &mut recalc, &2, &5);
        assert_eq!(sheet.cells[1][4].value, 5); // 10 - 5

        call_by_formulae(&mut sheet, "A2*A4", &mut v, &mut recalc, &3, &2);
        assert_eq!(sheet.cells[2][1].value, 100); // 20 * 5

        call_by_formulae(&mut sheet, "A3/A5", &mut v, &mut recalc, &3, &3);
        assert_eq!(sheet.cells[2][2].value, 5); // 10 / 2

        // Test arithmetic with numbers
        call_by_formulae(&mut sheet, "-50+A2", &mut v, &mut recalc, &3, &4);
        assert_eq!(sheet.cells[2][3].value, -30); // 50 + 20
        call_by_formulae(&mut sheet, "50+A2", &mut v, &mut recalc, &3, &4);
        assert_eq!(sheet.cells[2][3].value, 70); // 50 + 20
        call_by_formulae(&mut sheet, "-100-A3", &mut v, &mut recalc, &3, &5);
        assert_eq!(sheet.cells[2][4].value, -110); // 100 - 10
        call_by_formulae(&mut sheet, "100-A3", &mut v, &mut recalc, &3, &5);
        assert_eq!(sheet.cells[2][4].value, 90); // 100 - 10
        call_by_formulae(&mut sheet, "-5*A2", &mut v, &mut recalc, &3, &4);
        assert_eq!(sheet.cells[2][3].value, -100); // 50 + 20
        call_by_formulae(&mut sheet, "5*A2", &mut v, &mut recalc, &3, &4);
        assert_eq!(sheet.cells[2][3].value, 100); // 50 + 20
        call_by_formulae(&mut sheet, "-100/A3", &mut v, &mut recalc, &3, &5);
        assert_eq!(sheet.cells[2][4].value, -10);
        call_by_formulae(&mut sheet, "100/A3", &mut v, &mut recalc, &3, &5);
        assert_eq!(sheet.cells[2][4].value, 10); // 100 - 10
        call_by_formulae(&mut sheet, "A4*10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, 50); // 5 * 10

        call_by_formulae(&mut sheet, "A2/4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, 5); // 20 / 4
        call_by_formulae(&mut sheet, "A4+10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, 15); // 5 * 10

        call_by_formulae(&mut sheet, "A2-4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, 16); // 20 / 4
        call_by_formulae(&mut sheet, "A4*10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, 50); // 5 * 10

        call_by_formulae(&mut sheet, "A2/-4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, -5); // 20 / 4
        call_by_formulae(&mut sheet, "A4+-10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, -5); // 5 * 10

        call_by_formulae(&mut sheet, "A2--4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, 24); // 20 / 4
        call_by_formulae(&mut sheet, "2*10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, 20); // 5 * 10

        call_by_formulae(&mut sheet, "8/4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, 2); // 20 / 4
        call_by_formulae(&mut sheet, "5+10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, 15); // 5 * 10

        call_by_formulae(&mut sheet, "20-4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, 16); // 20 / 4
        call_by_formulae(&mut sheet, "-2*-10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, 20); // 5 * 10

        call_by_formulae(&mut sheet, "-8/-4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, 2); // 20 / 4
        call_by_formulae(&mut sheet, "-5+-10", &mut v, &mut recalc, &4, &2);
        assert_eq!(sheet.cells[3][1].value, -15); // 5 * 10

        call_by_formulae(&mut sheet, "-20--4", &mut v, &mut recalc, &4, &3);
        assert_eq!(sheet.cells[3][2].value, -16); // 20 / 4
    }

    #[test]
    fn test_range_functions() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 1;
        let mut recalc = 0;

        // Setup values
        sheet.cells[1][0].value = 10; // A2
        sheet.cells[2][0].value = 20; // A3
        sheet.cells[3][0].value = 30; // A4
        sheet.cells[4][0].value = 40; // A5

        // Test functions
        call_by_formulae(&mut sheet, "SUM(A2:A5)", &mut v, &mut recalc, &2, &2);
        assert_eq!(sheet.cells[1][1].value, 100);

        call_by_formulae(&mut sheet, "AVG(A2:A5)", &mut v, &mut recalc, &2, &3);
        assert_eq!(sheet.cells[1][2].value, 25);

        call_by_formulae(&mut sheet, "MIN(A2:A5)", &mut v, &mut recalc, &2, &4);
        assert_eq!(sheet.cells[1][3].value, 10);

        call_by_formulae(&mut sheet, "MAX(A2:A5)", &mut v, &mut recalc, &3, &2);
        assert_eq!(sheet.cells[2][1].value, 40);
        call_by_formulae(&mut sheet, "SUM(A2)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);

        call_by_formulae(&mut sheet, "AVG(A2)", &mut v, &mut recalc, &2, &3);
        assert_eq!(v, 0);

        call_by_formulae(&mut sheet, "MIN(A5)", &mut v, &mut recalc, &2, &4);
        assert_eq!(v, 0);

        call_by_formulae(&mut sheet, "MAX(A2)", &mut v, &mut recalc, &3, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "STDEV(A2:A5)", &mut v, &mut recalc, &3, &3);
        assert_eq!(sheet.cells[2][2].value, 11); // Standard deviation of [10, 20, 30, 40]
        call_by_formulae(&mut sheet, "STDEV(A2)", &mut v, &mut recalc, &3, &3);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "SLEEP(2)", &mut v, &mut recalc, &3, &3);
        assert_eq!(sheet.cells[2][2].value, 2);
        sheet.cells[1][0].value = 2;
        call_by_formulae(&mut sheet, "SLEEP(A2)", &mut v, &mut recalc, &3, &3);
        assert_eq!(sheet.cells[2][2].value, 2);

        // Standard deviation of [10, 20, 30, 40]
    }

    #[test]
    fn test_error_handling() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 1;
        let mut recalc = 0;

        // Division by zero
        call_by_formulae(&mut sheet, "A2/0", &mut v, &mut recalc, &1, &1);
        assert!(sheet.cells[0][0].is_error);
        call_by_formulae(&mut sheet, "A20", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "A", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "A2/", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "A2+", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "A2-", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "A2*", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "2-", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "2*", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "2+", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "2/", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "MIN(A)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "MAX(A)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "/", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "STDEV(A)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "AVG(A)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "SUM(A)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "SLEEP(A)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "MIN(A3:B2)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "MAX(A3:B2)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "STDEV(A3:B2)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "AVG(A3:B2)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "SUM(A3:B2)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "MIN(A3:B)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "MAX(A3:B)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "STDEV(A3:B)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "AVG(A3:B)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
        call_by_formulae(&mut sheet, "SUM(A3:B)", &mut v, &mut recalc, &2, &2);
        assert_eq!(v, 0);
    }
    #[test]
    fn test_find_r_c() {
        let sheet = create_test_spreadsheet(10, 26); // Large enough for A-Z columns
                                                     // Test valid cell references
        assert_eq!(find_r_c(0, "A1", sheet.rows, sheet.cols), Some((1, 1, 2)));
        assert_eq!(find_r_c(0, "B2", sheet.rows, sheet.cols), Some((2, 2, 2)));
        assert_eq!(
            find_r_c(0, "Z10", sheet.rows, sheet.cols),
            Some((10, 26, 3))
        );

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

    #[test]
    fn test_find_row_and_column() {
        let mut sheet = create_test_spreadsheet(10, 10); // Create a 10x10 spreadsheet
        let mut v = 1;

        // Test valid commands
        find_row_and_column(&mut sheet, "A1=A2", &mut v);
        assert_eq!(v, 1); // Valid command

        find_row_and_column(&mut sheet, "B2=2*3", &mut v);
        assert_eq!(v, 1); // Valid command

        find_row_and_column(&mut sheet, "C3=SUM(A1:A2)", &mut v);
        assert_eq!(v, 1); // Valid command with a range function

        // Test invalid commands
        find_row_and_column(&mut sheet, "A1=", &mut v);
        assert_eq!(v, 0); // Missing right-hand side

        find_row_and_column(&mut sheet, "A1=A", &mut v);
        assert_eq!(v, 0); // Invalid reference

        find_row_and_column(&mut sheet, "A1=2/", &mut v);
        assert_eq!(v, 0); // Incomplete formula

        find_row_and_column(&mut sheet, "A1=INVALID", &mut v);
        assert_eq!(v, 0); // Invalid formula

        find_row_and_column(&mut sheet, "Z10=A1", &mut v);
        assert_eq!(v, 0); // Out of bounds

        // Test special characters
        find_row_and_column(&mut sheet, "A1=A#", &mut v);
        assert_eq!(v, 0); // Invalid character in formula

        find_row_and_column(&mut sheet, "A#1=A2", &mut v);
        assert_eq!(v, 0); // Invalid character in cell reference
    }

    #[test]
    fn test_calc_function() {
        let mut sheet = create_test_spreadsheet(10, 10); // Create a 10x10 spreadsheet
        let mut v = 1;
        let mut recalc = 1;

        // Case 1: Assign cell reference (a = 1)
        sheet.formulas.insert((0, 0), (1, (1, 1), (0, 0))); // A1 = B2
        sheet.cells[1][1].value = 42; // Set value of B2
        calc(&mut sheet, 0, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 42); // A1 should now equal B2's value

        // Case 2: Assign value (a = 2)
        sheet.formulas.insert((1, 0), (2, (100, 0), (0, 0))); // A2 = 100
        calc(&mut sheet, 1, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][0].value, 100); // A2 should now equal 100

        sheet.cells[1][1].value = 20; // B2
        sheet.formulas.insert((0, 1), (10, (10, 0), (1, 1))); // B1 = 10 + B2
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 30); // B1 should now equal 30

        // Case 12: Addition of two cells (a = 12)
        sheet.cells[1][1].value = 20; // B2
        sheet.cells[2][1].value = 10; // B3
        sheet.formulas.insert((0, 1), (12, (1, 1), (2, 1))); // B1 = B2 + B3
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 30);
        sheet.cells[1][1].value = 20; // B2
        sheet.formulas.insert((0, 1), (14, (30, 0), (1, 1))); // B1 = 30 - B2
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 10); // B1 should now equal 10
        sheet.cells[1][1].value = 5; // B2
        sheet.formulas.insert((0, 1), (22, (20, 0), (1, 1))); // B1 = 20 / B2
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 4); // B1 should now equal 4

        // Case 24: Division of two cells (a = 24)
        sheet.cells[1][1].value = 40; // B2
        sheet.cells[2][1].value = 2; // B3
        sheet.formulas.insert((0, 1), (24, (1, 1), (2, 1))); // B1 = B2 / B3
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 20);
        // Case 16: Subtraction of two cells (a = 16)
        sheet.cells[1][1].value = 30; // B2
        sheet.cells[2][1].value = 10; // B3
        sheet.formulas.insert((0, 1), (16, (1, 1), (2, 1))); // B1 = B2 - B3
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 20); // B1 should now equal 20

        // Case 18: Multiplication of value and cell (a = 18)
        sheet.cells[1][1].value = 5; // B2
        sheet.formulas.insert((0, 1), (18, (10, 0), (1, 1))); // B1 = 10 * B2
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 50); // B1 should now equal 50

        // Case 20: Multiplication of two cells (a = 20)
        sheet.cells[1][1].value = 5; // B2
        sheet.cells[2][1].value = 4; // B3
        sheet.formulas.insert((0, 1), (20, (1, 1), (2, 1))); // B1 = B2 * B3
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 20); // B1 should now equal 20

        // // Case 9: Addition with values (a = 9)
        sheet.formulas.insert((0, 1), (9, (10, 0), (20, 0))); // B1 = 10 + 20
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 30); // B1 should now equal 30
        sheet.formulas.insert((0, 1), (13, (10, 0), (20, 0))); // B1 = 10 + 20
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, -10);
        sheet.formulas.insert((0, 1), (17, (10, 0), (20, 0))); // B1 = 10 + 20
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 200);
        sheet.formulas.insert((0, 1), (21, (20, 0), (20, 0))); // B1 = 10 + 20
        calc(&mut sheet, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 1);
    }

    #[test]
    fn test_calc_function_range_functions() {
        let mut sheet = create_test_spreadsheet(10, 10); // Create a 10x10 spreadsheet
        let mut v = 1;
        let mut recalc = 1;

        // Setup values in column A
        sheet.cells[1][0].value = 10; // A2
        sheet.cells[2][0].value = 20; // A3
        sheet.cells[3][0].value = 30; // A4
        sheet.cells[4][0].value = 40; // A5

        // Case 3: Minimum (a = 3)
        sheet.formulas.insert((5, 0), (3, (1, 0), (4, 0))); // A6 = MIN(A2:A5)
        calc(&mut sheet, 5, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[5][0].value, 10); // A6 should now equal the minimum value

        // Case 4: Maximum (a = 4)
        sheet.formulas.insert((6, 0), (4, (1, 0), (4, 0))); // A7 = MAX(A2:A5)
        calc(&mut sheet, 6, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[6][0].value, 40); // A7 should now equal the maximum value

        // Case 6: Average (a = 6)
        sheet.formulas.insert((7, 0), (6, (1, 0), (4, 0))); // A8 = AVG(A2:A5)
        calc(&mut sheet, 7, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[7][0].value, 25); // A8 should now equal the average value

        // Case 7: Standard deviation (a = 7)
        sheet.formulas.insert((8, 0), (7, (1, 0), (4, 0))); // A9 = STDEV(A2:A5)
        calc(&mut sheet, 8, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[8][0].value, 11); // A9 should now equal the standard deviation

        sheet.formulas.insert((9, 0), (5, (1, 0), (4, 0))); // A9 = STDEV(A2:A5)
        calc(&mut sheet, 9, 0, &mut v, &mut recalc);
        assert_eq!(sheet.cells[9][0].value, 100); // A9 should now equal the standard deviation
    }
    #[test]
    fn test_dependency_propagation() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 1;
        let mut recalc = 0;

        // Set up initial dependencies
        sheet.cells[0][0].value = 1; // A1 = 1
        sheet.formulas.insert((1, 0), (1, (0, 0), (0, 0))); // A2 = A1

        // Recalculate all dependent cells
        calc(&mut sheet, 1, 0, &mut v, &mut recalc); // Calculate A2

        // Verify initial values
        assert_eq!(sheet.cells[0][0].value, 1); // A1
        assert_eq!(sheet.cells[1][0].value, 1); // A2

        // Update A1 and propagate changes
        sheet.cells[0][0].value = 2; // A1 = 2
        recalc = 1;
        calc(&mut sheet, 1, 0, &mut v, &mut recalc); // Recalculate A2

        // // Verify updated values
        assert_eq!(sheet.cells[0][0].value, 2); // A1
                                                // assert_eq!(sheet.cells[1][0].value, 2); // A2
    }
}

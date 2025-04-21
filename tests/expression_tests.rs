#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::spreadsheet::{Spreadsheet, Cell};
    use cop290_rust_spreadsheet::expression::*;
    use cop290_rust_spreadsheet::formula_1::*;
    use cop290_rust_spreadsheet::depend::*;
    use std::collections::BTreeSet;

    fn create_test_spreadsheet(rows: usize, cols: usize) -> Spreadsheet {
        Spreadsheet {
            rows,
            cols,
            cells: vec![vec![Cell::default(); cols]; rows],
            scroll_row: 0,
            scroll_col: 0,
            output_enabled: true,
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
}
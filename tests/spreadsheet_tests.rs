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
    fn test_find_r_c() {
        assert_eq!(find_r_c(0, "A1"), Some((1, 1, 2)));
        assert_eq!(find_r_c(0, "Z99"), Some((99, 26, 3)));
        assert_eq!(find_r_c(0, "AA10"), Some((10, 27, 4)));
        assert_eq!(find_r_c(0, "1A"), None);
    }

    #[test]
    fn test_find_val() {
        assert_eq!(find_val(0, "123"), Some((123, 3)));
        assert_eq!(find_val(0, "00123"), Some((123, 5)));
        assert_eq!(find_val(0, "abc"), Some((0, 0)));
    }

    #[test]
    fn test_check() {
        let sheet = create_test_spreadsheet(10, 10);
        assert!(check(&sheet, 1, 1));
        assert!(!check(&sheet, 0, 1));
        assert!(!check(&sheet, 11, 1));
    }

    #[test]
    fn test_assignvalue() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        assignvalue(&mut sheet, 0, 0, 42, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 42);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_assigncell() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        sheet.cells[1][1].value = 10;
        assigncell(&mut sheet, 0, 0, 1, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 10);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_minimum() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 5;
        minimum(&mut sheet, 1, 1, 0, 0, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 5);
    }

    #[test]
    fn test_maximum() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 5;
        maximum(&mut sheet, 1, 1, 0, 0, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 10);
    }

    #[test]
    fn test_summation() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 5;
        summation(&mut sheet, 1, 1, 0, 0, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 15);
    }

    #[test]
    fn test_average() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 20;
        average(&mut sheet, 1, 1, 0, 0, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 15);
    }

    #[test]
    fn test_stdev() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 20;
        stdev(&mut sheet, 1, 1, 0, 0, 0, 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 5); // Rounded standard deviation
    }

    #[test]
    fn test_find_row_and_column() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        find_row_and_column(&mut sheet, "A1=10", &mut v);
        assert_eq!(sheet.cells[0][0].value, 10);
    }

    // #[test]
    // fn test_group_assign() {
    //     let mut sheet = create_test_spreadsheet(5, 5);
    //     let mut v = 0;
    //     group_assign("A1={}", "{}", 1, 3, &mut sheet, &mut v);
    //     assert_eq!(sheet.cells[0][0].value, 1);
    //     assert_eq!(sheet.cells[1][0].value, 2);
    //     assert_eq!(sheet.cells[2][0].value, 3);
    // }

    // #[test]
    // fn test_export_to_csv() {
    //     let mut sheet = create_test_spreadsheet(2, 2);
    //     sheet.cells[0][0].value = 10;
    //     sheet.cells[0][1].value = 20;
    //     sheet.cells[1][0].value = 30;
    //     sheet.cells[1][1].value = 40;
    //     let result = export_to_csv("test.csv", &sheet);
    //     assert!(result.is_ok());
    // }

    // #[test]
    // fn test_init_from_csv() {
    //     let mut sheet = create_test_spreadsheet(2, 2);
    //     init_from_csv("test.csv", &mut sheet);
    //     assert_eq!(sheet.cells[0][0].value, 10);
    //     assert_eq!(sheet.cells[0][1].value, 20);
    //     assert_eq!(sheet.cells[1][0].value, 30);
    //     assert_eq!(sheet.cells[1][1].value, 40);
    // }
}

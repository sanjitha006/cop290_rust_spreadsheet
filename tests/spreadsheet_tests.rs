#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::spreadsheet::{Spreadsheet, Cell};
    use cop290_rust_spreadsheet::expression::*;
    use cop290_rust_spreadsheet::spreadsheet::*;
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

    #[test]
    fn test_spreadsheet_initialization() {
        let sheet = create_test_spreadsheet(3, 3);
        assert_eq!(sheet.rows, 3);
        assert_eq!(sheet.cols, 3);
        assert_eq!(sheet.cells.len(), 3);
        assert_eq!(sheet.cells[0].len(), 3);
    }

    #[test]
    fn test_cell_default() {
        let cell = Cell::default();
        assert_eq!(cell.value, 0);
        assert!(!cell.is_error);
        assert!(cell.formula.is_empty());
        assert!(cell.adj.is_empty());
        assert!(cell.radj.is_empty());
    }

    #[test]
    fn test_dfs_add_depend() {
        let mut sheet = create_test_spreadsheet(3, 3);
        sheet.cells[0][0].adj.insert((1, 1));
        dfs_add_depend(&mut sheet, 0, 0);
        assert!(sheet.cells[1][1].radj.contains(&(0, 0)));
    }

    #[test]
    fn test_dfs_remove_depend() {
        let mut sheet = create_test_spreadsheet(3, 3);
        sheet.cells[0][0].adj.insert((1, 1));
        sheet.cells[1][1].radj.insert((0, 0));
        let x= sheet.cells[0][0].adj.clone();
        dfs_remove_depend(&mut sheet,&x, 0, 0);
        assert!(!sheet.cells[1][1].radj.contains(&(0, 0)));
    }

    #[test]
    fn test_check_cycle() {
        let mut sheet = create_test_spreadsheet(3, 3);
        sheet.cells[0][0].adj.insert((1, 1));
        sheet.cells[1][1].radj.insert((0, 0));
        sheet.cells[1][1].adj.insert((0, 0)); // Creates a cycle
        sheet.cells[0][0].radj.insert((1, 1));
        assert!(!check_cycle(&mut sheet, 0, 0));
    }

    #[test]
    fn test_recalculate() {
        let mut sheet = create_test_spreadsheet(3, 3);
        sheet.cells[0][0].value = 10;
        sheet.cells[0][0].adj.insert((1, 1));
        sheet.cells[1][1].value = 20;
        recalculate(&mut sheet, 0, 0);
        assert_eq!(sheet.cells[1][1].value, 20); // No change since no formula
    }

    #[test]
    fn test_delete_node() {
        let mut radj = BTreeSet::new();
        radj.insert((1, 1));
        delete_node(&mut radj, 1, 1);
        assert!(!radj.contains(&(1, 1)));
    }

    #[test]
    fn test_insert() {
        let mut set = BTreeSet::new();
        let updated_set = insert(set, 1, 1);
        assert!(updated_set.contains(&(1, 1)));
    }

    #[test]
    fn test_display_term() {
        let sheet = create_test_spreadsheet(3, 3);
        display_term(&sheet, 3, 3);
        // This test ensures no runtime errors occur during display
    }

    #[test]
    fn test_main_functionality() {
        // Simulate main.rs functionality
        let mut sheet = create_test_spreadsheet(3, 3);
        let mut v = 0;
        find_row_and_column(&mut sheet, "A1=10", &mut v);
        assert_eq!(sheet.cells[0][0].value, 10);
    }

    #[test]
    fn test_display_spreadsheet() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 42;
        sheet.cells[0][1].is_error = true;
        
        // Test with output enabled
        sheet.output_enabled = true;
        display_spreadsheet(&sheet);
        
        // Test with output disabled
        sheet.output_enabled = false;
        display_spreadsheet(&sheet);
    }

    #[test]
    fn test_handle_scrolling() {
        let mut sheet = create_test_spreadsheet(30, 30);
        
        // Test scrolling up
        sheet.scroll_row = 20;
        handle_scrolling(&mut sheet, "w");
        assert_eq!(sheet.scroll_row, 10);
        
        // Test scrolling left
        sheet.scroll_col = 20;
        handle_scrolling(&mut sheet, "a");
        assert_eq!(sheet.scroll_col, 10);
        
        // Test scrolling down
        sheet.scroll_row = 0;
        handle_scrolling(&mut sheet, "s");
        assert_eq!(sheet.scroll_row, 10);
        
        // Test scrolling right
        sheet.scroll_col = 0;
        handle_scrolling(&mut sheet, "d");
        assert_eq!(sheet.scroll_col, 10);
        
        // Test invalid direction
        let prev_row = sheet.scroll_row;
        let prev_col = sheet.scroll_col;
        handle_scrolling(&mut sheet, "x");
        assert_eq!(sheet.scroll_row, prev_row);
        assert_eq!(sheet.scroll_col, prev_col);
        
        // Test edge cases
        sheet.scroll_row = 0;
        handle_scrolling(&mut sheet, "w"); // Try scrolling up at top
        assert_eq!(sheet.scroll_row, 0);
        
        sheet.scroll_col = 0;
        handle_scrolling(&mut sheet, "a"); // Try scrolling left at leftmost
        assert_eq!(sheet.scroll_col, 0);
    }

    #[test]
    fn test_output_enabling() {
        let mut sheet = create_test_spreadsheet(5, 5);
        
        // Test disable_output
        sheet.output_enabled = true;
        disable_output(&mut sheet);
        assert!(!sheet.output_enabled);
        
        // Test enable_output
        sheet.output_enabled = false;
        enable_output(&mut sheet);
        assert!(sheet.output_enabled);
    }

    #[test]
    fn test_scroll_to() {
        let mut sheet = create_test_spreadsheet(100, 100);
        
        // Test valid cell references
        scroll_to(&mut sheet, "A1");
        assert_eq!(sheet.scroll_row, 0);
        assert_eq!(sheet.scroll_col, 0);
        
        scroll_to(&mut sheet, "Z26");
        assert_eq!(sheet.scroll_row, 25);
        assert_eq!(sheet.scroll_col, 25);
        
        // Test invalid inputs
        let prev_row = sheet.scroll_row;
        let prev_col = sheet.scroll_col;
        
        scroll_to(&mut sheet, "invalid");
        assert_eq!(sheet.scroll_row, prev_row);
        assert_eq!(sheet.scroll_col, prev_col);
        
        scroll_to(&mut sheet, "ZZ1000"); // Out of bounds
        assert_eq!(sheet.scroll_row, prev_row);
        assert_eq!(sheet.scroll_col, prev_col);
        
        scroll_to(&mut sheet, ""); // Empty string
        assert_eq!(sheet.scroll_row, prev_row);
        assert_eq!(sheet.scroll_col, prev_col);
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
    //     assert_eq!(sheet.cells[1][1].value, 40)// }
}
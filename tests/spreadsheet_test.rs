#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::spreadsheet::{
        Spreadsheet, Cell, base_26, display_spreadsheet, 
        handle_scrolling, disable_output, enable_output, scroll_to
    };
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
            dependencies: HashMap::new(),
            recalcs: HashSet::new(),
        }
    }

    #[test]
    fn test_base_26() {
        // Test column name conversion
        assert_eq!(base_26(1), "A");
        assert_eq!(base_26(26), "Z");
        assert_eq!(base_26(27), "AA");
        assert_eq!(base_26(52), "AZ");
        assert_eq!(base_26(702), "ZZ");
    }

    #[test]
    fn test_display_spreadsheet() {
        let mut sheet = create_test_spreadsheet(5, 5);
        
        // Test with empty sheet
        sheet.output_enabled = true;
        display_spreadsheet(&sheet);

        // Test with some values
        sheet.cells[0][0].value = 42;
        sheet.cells[1][1].value = 100;
        sheet.cells[2][2].is_error = true;
        display_spreadsheet(&sheet);

        // Test with output disabled
        sheet.output_enabled = false;
        display_spreadsheet(&sheet);
    }

    #[test]
    fn test_handle_scrolling() {
        let mut sheet = create_test_spreadsheet(20, 20);

        // Test scrolling down
        handle_scrolling(&mut sheet, "s");
        assert_eq!(sheet.scroll_row, 10);

        // Test scrolling up
        handle_scrolling(&mut sheet, "w");
        assert_eq!(sheet.scroll_row, 0);

        // Test scrolling right
        handle_scrolling(&mut sheet, "d");
        assert_eq!(sheet.scroll_col, 10);

        // Test scrolling left
        handle_scrolling(&mut sheet, "a");
        assert_eq!(sheet.scroll_col, 0);

        // Test edge cases
        // Try scrolling up when at top
        handle_scrolling(&mut sheet, "w");
        assert_eq!(sheet.scroll_row, 0);

        // Try scrolling left when at leftmost
        handle_scrolling(&mut sheet, "a");
        assert_eq!(sheet.scroll_col, 0);

        // Try scrolling beyond bottom
        // sheet.scroll_row = sheet.rows - 5;
        // handle_scrolling(&mut sheet, "s");
        // assert_eq!(sheet.scroll_row, sheet.rows - 10);

        // // Try scrolling beyond right
        // sheet.scroll_col = sheet.cols - 5;
        // handle_scrolling(&mut sheet, "d");
        // assert_eq!(sheet.scroll_col, sheet.cols - 10);
    }

    #[test]
    fn test_output_control() {
        let mut sheet = create_test_spreadsheet(5, 5);
        
        // Test disable_output
        sheet.output_enabled = true;
        disable_output(&mut sheet);
        assert!(!sheet.output_enabled);

        // Test enable_output
        enable_output(&mut sheet);
        assert!(sheet.output_enabled);
    }

    #[test]
    fn test_scroll_to() {
        let mut sheet = create_test_spreadsheet(20, 26);
        let mut v = 0;

        // Test valid cell references
        scroll_to(&mut sheet, "A1", &mut v);
        assert_eq!(sheet.scroll_row, 0);
        assert_eq!(sheet.scroll_col, 0);
        assert_eq!(v, 1);

        scroll_to(&mut sheet, "Z20", &mut v);
        assert_eq!(sheet.scroll_row, 19);
        assert_eq!(sheet.scroll_col, 25);
        assert_eq!(v, 1);

        // // Test invalid inputs
        scroll_to(&mut sheet, "AA1", &mut v);  // Beyond column range
        assert_eq!(v, 0);

        scroll_to(&mut sheet, "A21", &mut v);  // Beyond row range
        assert_eq!(v, 0);

        scroll_to(&mut sheet, "invalid", &mut v);  // Invalid format
        assert_eq!(v, 0);
    }

    #[test]
    fn test_cell_creation() {
        let cell = Cell::new();
        assert_eq!(cell.value, 0);
        assert!(!cell.is_error);
    }

    #[test]
    fn test_spreadsheet_creation() {
        let sheet = create_test_spreadsheet(10, 15);
        
        assert_eq!(sheet.rows, 10);
        assert_eq!(sheet.cols, 15);
        assert_eq!(sheet.scroll_row, 0);
        assert_eq!(sheet.scroll_col, 0);
        assert!(sheet.output_enabled);
        assert!(sheet.cells[0][0].value == 0);
        assert!(!sheet.cells[0][0].is_error);
    }
}
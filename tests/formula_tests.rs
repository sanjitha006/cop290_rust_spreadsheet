#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::formula_1::*;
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
    fn test_additionwithvalues() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        additionwithvalues(&mut sheet, (0, 0), 10, 20, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 30);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;

        additionwithvalues(&mut sheet, (0, 0), 10, 20, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 30);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_additionofvalueandcell() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 15;
        let mut v = 0;
        let mut recalc = 0;

        additionofvalueandcell(&mut sheet, (0, 0), 10, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 25);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        additionofvalueandcell(&mut sheet, (0, 0), 10, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 25);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_additionofcellandvalue() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 5;
        let mut v = 0;
        let mut recalc = 0;

        additionofcellandvalue(&mut sheet, (1, 1), (0, 0), 10, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 15);
        assert!(!sheet.cells[1][1].is_error);
        recalc = 1;
        additionofcellandvalue(&mut sheet, (1, 1), (0, 0), 10, &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 15);
        assert!(!sheet.cells[1][1].is_error);
    }

    #[test]
    fn test_additionwithcells() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 5;
        sheet.cells[0][1].value = 10;
        let mut v = 0;
        let mut recalc = 0;

        additionwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 15);
        assert!(!sheet.cells[1][1].is_error);
        recalc = 1;
        additionwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 15);
        assert!(!sheet.cells[1][1].is_error);
    }

    #[test]
    fn test_subtractionwithvalues() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        subtractionwithvalues(&mut sheet, (0, 0), 10, 5, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;

        subtractionwithvalues(&mut sheet, (0, 0), 10, 5, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_subtractionwithcells() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 5;
        let mut v = 0;
        let mut recalc = 0;

        subtractionwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 5);
        assert!(!sheet.cells[1][1].is_error);
        recalc = 1;
        subtractionwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 5);
        assert!(!sheet.cells[1][1].is_error);
    }

    #[test]
    fn test_subtractionofcellandvalue() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 20;
        let mut v = 0;
        let mut recalc = 0;

        subtractionofcellandvalue(&mut sheet, (0, 0), (0, 1), 5, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 15);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        subtractionofcellandvalue(&mut sheet, (0, 0), (0, 1), 5, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 15);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_subtractionofvalueandcell() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 5;
        let mut v = 0;
        let mut recalc = 0;

        subtractionofvalueandcell(&mut sheet, (0, 0), 20, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 15);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        subtractionofvalueandcell(&mut sheet, (0, 0), 20, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 15);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_multiplicationwithvalues() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        multiplicationwithvalues(&mut sheet, (0, 0), 3, 4, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 12);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;

        multiplicationwithvalues(&mut sheet, (0, 0), 3, 4, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 12);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_multiplicationofcellandvalue() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 4;
        let mut v = 0;
        let mut recalc = 0;

        multiplicationofcellandvalue(&mut sheet, (0, 0), (0, 1), 3, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 12);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        multiplicationofcellandvalue(&mut sheet, (0, 0), (0, 1), 3, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 12);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_multiplicationofvalueandcell() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 5;
        let mut v = 0;
        let mut recalc = 0;

        multiplicationofvalueandcell(&mut sheet, (0, 0), 3, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 15);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        multiplicationofvalueandcell(&mut sheet, (0, 0), 3, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 15);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_multiplicationwithcells() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 3;
        sheet.cells[0][1].value = 4;
        let mut v = 0;
        let mut recalc = 0;

        multiplicationwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 12);
        assert!(!sheet.cells[1][1].is_error);
        recalc = 1;
        multiplicationwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 12);
        assert!(!sheet.cells[1][1].is_error);
    }

    #[test]
    fn test_divisionwithcells() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 10;
        sheet.cells[0][1].value = 2;
        let mut v = 0;
        let mut recalc = 0;

        divisionwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 5);
        assert!(!sheet.cells[1][1].is_error);
        recalc = 1;
        divisionwithcells(&mut sheet, (1, 1), (0, 0), (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[1][1].value, 5);
        assert!(!sheet.cells[1][1].is_error);
    }

    #[test]
    fn test_divisionofcellandvalue() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 10;
        let mut v = 0;
        let mut recalc = 0;

        divisionofcellandvalue(&mut sheet, (0, 0), (0, 1), 2, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        divisionofcellandvalue(&mut sheet, (0, 0), (0, 1), 2, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_divisionofvalueandcell() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][1].value = 2;
        let mut v = 0;
        let mut recalc = 0;

        divisionofvalueandcell(&mut sheet, (0, 0), 10, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);
        recalc = 1;
        divisionofvalueandcell(&mut sheet, (0, 0), 10, (0, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
    }

    #[test]
    fn test_divisionwithvalues() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        divisionwithvalues(&mut sheet, (0, 0), 10, 2, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;

        divisionwithvalues(&mut sheet, (0, 0), 10, 2, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 5);
        assert!(!sheet.cells[0][0].is_error);

        divisionwithvalues(&mut sheet, (0, 0), 10, 0, &mut v, &mut recalc);
        assert!(sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_minimum() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 5;
        sheet.cells[0][1].value = 3;
        sheet.cells[1][0].value = 8;
        sheet.cells[1][1].value = 1;
        sheet.cells[1][2].value = 10;
        sheet.cells[1][3].value = 18;
        let mut v = 0;
        let mut recalc = 0;

        minimum(&mut sheet, (0, 0), (1, 0), (1, 3), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 1);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        minimum(&mut sheet, (0, 0), (1, 0), (1, 3), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 1);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_maximum() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 5;
        sheet.cells[0][1].value = 3;
        sheet.cells[1][0].value = 8;
        sheet.cells[1][1].value = 1;
        let mut v = 0;
        let mut recalc = 0;

        maximum(&mut sheet, (0, 0), (1, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 8);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        maximum(&mut sheet, (0, 0), (1, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 8);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_summation() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 5;
        sheet.cells[0][1].value = 3;
        sheet.cells[1][0].value = 8;
        sheet.cells[1][1].value = 1;
        let mut v = 0;
        let mut recalc = 0;

        summation(&mut sheet, (0, 0), (1, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 9);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        summation(&mut sheet, (0, 0), (1, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 9);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_average() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[0][0].value = 5;
        sheet.cells[0][1].value = 3;
        sheet.cells[1][0].value = 8;
        sheet.cells[1][1].value = 1;
        let mut v = 0;
        let mut recalc = 0;

        average(&mut sheet, (0, 0), (1, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 4);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        average(&mut sheet, (0, 0), (1, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 4);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_stdev() {
        let mut sheet = create_test_spreadsheet(5, 5);
        sheet.cells[1][1].value = 2;
        sheet.cells[1][2].value = 4;
        sheet.cells[2][1].value = 4;
        sheet.cells[2][2].value = 4;
        let mut v = 0;
        let mut recalc = 0;

        stdev(&mut sheet, (0, 0), (1, 1), (2, 2), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 1); // Rounded standard deviation
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        stdev(&mut sheet, (0, 0), (1, 1), (2, 2), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 1);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_assignvalue() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        assignvalue(&mut sheet, (0, 0), 42, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 42);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        assignvalue(&mut sheet, (0, 0), 42, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 42);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_assigncell() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        sheet.cells[1][1].value = 10;
        assigncell(&mut sheet, (0, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 10);
        assert!(!sheet.cells[0][0].is_error);

        recalc = 1;
        assigncell(&mut sheet, (0, 0), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 10);
        assert!(!sheet.cells[0][0].is_error);
    }

    #[test]
    fn test_sleep() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Test sleep with direct value
        sleep_value(&mut sheet, (0, 0), -1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, -1);
        assert!(!sheet.cells[0][0].is_error);

        // Test sleep with cell reference
        sheet.cells[1][1].value = 2; // Set sleep duration in another cell
        sleep_cell(&mut sheet, (0, 1), (1, 1), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][1].value, 2);
        assert!(!sheet.cells[0][1].is_error);

        // Test with recalculation
        recalc = 1;
        sleep_value(&mut sheet, (0, 0), 1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, 1);
        assert!(!sheet.cells[0][0].is_error);
        // recalc = 1;
        sleep_value(&mut sheet, (0, 0), -1, &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][0].value, -1);
        assert!(!sheet.cells[0][0].is_error);

        // Test with error case - negative sleep duration
        sheet.cells[1][2].value = 2;
        sleep_cell(&mut sheet, (0, 2), (1, 2), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][2].value, 2);
        assert!(!sheet.cells[0][2].is_error);
        sheet.cells[1][2].value = -2;
        sleep_cell(&mut sheet, (0, 2), (1, 2), &mut v, &mut recalc);
        assert_eq!(sheet.cells[0][2].value, -2);
        assert!(!sheet.cells[0][2].is_error);
    }

    #[test]
    fn test_addition_operations() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Case 1: Addition of Cell and Value
        sheet.cells[0][0].is_error = true; // A1
        additionofcellandvalue(&mut sheet, (1, 1), (0, 0), 5, &mut v, &mut recalc); // B2 = A1 + 5
        assert!(sheet.cells[1][1].is_error);

        // Case 2: Addition of Value and Cell
        sheet.cells[0][1].is_error = true; // B1
        additionofvalueandcell(&mut sheet, (1, 2), 10, (0, 1), &mut v, &mut recalc); // C2 = 10 + B1
        assert!(sheet.cells[1][2].is_error);

        // Case 3: Addition of Cell and Cell
        sheet.cells[0][0].is_error = true; // A1
        sheet.cells[0][1].value = 20; // B1
        additionwithcells(&mut sheet, (1, 3), (0, 0), (0, 1), &mut v, &mut recalc); // D2 = A1 + B1
        assert!(sheet.cells[1][3].is_error);
    }

    #[test]
    fn test_subtraction_operations() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Subtraction of Cell and Value
        sheet.cells[0][0].is_error = true; // A1
        subtractionofcellandvalue(&mut sheet, (1, 1), (0, 0), 5, &mut v, &mut recalc); // B2 = A1 - 5
        assert!(sheet.cells[1][1].is_error);

        // Subtraction of Value and Cell
        sheet.cells[0][1].is_error = true; // B1
        subtractionofvalueandcell(&mut sheet, (1, 2), 20, (0, 1), &mut v, &mut recalc); // C2 = 20 - B1
        assert!(sheet.cells[1][2].is_error);

        // Subtraction of Cell and Cell
        sheet.cells[0][0].is_error = true; // A1
        sheet.cells[0][1].value = 5; // B1
        subtractionwithcells(&mut sheet, (1, 3), (0, 0), (0, 1), &mut v, &mut recalc); // D2 = A1 - B1
        assert!(sheet.cells[1][3].is_error);
    }

    #[test]
    fn test_multiplication_operations() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Multiplication of Cell and Value
        sheet.cells[0][0].is_error = true; // A1
        multiplicationofcellandvalue(&mut sheet, (1, 1), (0, 0), 3, &mut v, &mut recalc); // B2 = A1 * 3
        assert!(sheet.cells[1][1].is_error);

        // Multiplication of Value and Cell
        sheet.cells[0][1].is_error = true; // B1
        multiplicationofvalueandcell(&mut sheet, (1, 2), 3, (0, 1), &mut v, &mut recalc); // C2 = 3 * B1
        assert!(sheet.cells[1][2].is_error);

        // Multiplication of Cell and Cell
        sheet.cells[0][0].is_error = true; // A1
        sheet.cells[0][1].value = 4; // B1
        multiplicationwithcells(&mut sheet, (1, 3), (0, 0), (0, 1), &mut v, &mut recalc); // D2 = A1 * B1
        assert!(sheet.cells[1][3].is_error);
    }

    #[test]
    fn test_division_operations() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Division of Cell and Value
        sheet.cells[0][0].is_error = true; // A1
        divisionofcellandvalue(&mut sheet, (1, 1), (0, 0), 2, &mut v, &mut recalc); // B2 = A1 / 2
        assert!(sheet.cells[1][1].is_error);

        // Division of Value and Cell
        sheet.cells[0][1].is_error = true; // B1
        divisionofvalueandcell(&mut sheet, (1, 2), 10, (0, 1), &mut v, &mut recalc); // C2 = 10 / B1
        assert!(sheet.cells[1][2].is_error);

        // Division of Cell and Cell
        sheet.cells[0][0].is_error = true; // A1
        sheet.cells[0][1].value = 2; // B1
        divisionwithcells(&mut sheet, (1, 3), (0, 0), (0, 1), &mut v, &mut recalc); // D2 = A1 / B1
        assert!(sheet.cells[1][3].is_error);
        recalc = 1;
        sheet.cells[0][0].is_error = true; // A1
        divisionofcellandvalue(&mut sheet, (1, 1), (0, 0), 2, &mut v, &mut recalc); // B2 = A1 / 2
        assert!(sheet.cells[1][1].is_error);

        // Division of Value and Cell
        sheet.cells[0][1].is_error = true; // B1
        divisionofvalueandcell(&mut sheet, (1, 2), 10, (0, 1), &mut v, &mut recalc); // C2 = 10 / B1
        assert!(sheet.cells[1][2].is_error);

        // Division of Cell and Cell
        sheet.cells[0][0].is_error = true; // A1
        sheet.cells[0][1].value = 2; // B1
        divisionwithcells(&mut sheet, (1, 3), (0, 0), (0, 1), &mut v, &mut recalc); // D2 = A1 / B1
        assert!(sheet.cells[1][3].is_error);
    }
    #[test]
    fn test_range_functions() {
        let mut sheet = create_test_spreadsheet(5, 5);
        let mut v = 0;
        let mut recalc = 0;

        // Set up values in a range
        sheet.cells[0][0].is_error = true; // A1
        sheet.cells[0][1].value = 10; // B1
        sheet.cells[1][0].value = 15; // A2
        sheet.cells[1][1].value = 20; // B2

        // Test SUM
        summation(&mut sheet, (2, 2), (0, 0), (1, 1), &mut v, &mut recalc); // C3 = SUM(A1:B2)
        assert!(sheet.cells[2][2].is_error);

        // Test AVG
        average(&mut sheet, (2, 3), (0, 0), (1, 1), &mut v, &mut recalc); // D3 = AVG(A1:B2)
        assert!(sheet.cells[2][3].is_error);

        // Test MIN
        minimum(&mut sheet, (3, 2), (0, 0), (1, 1), &mut v, &mut recalc); // C4 = MIN(A1:B2)
        assert!(sheet.cells[3][2].is_error);

        // Test MAX
        maximum(&mut sheet, (3, 3), (0, 0), (1, 1), &mut v, &mut recalc); // D4 = MAX(A1:B2)
        assert!(sheet.cells[3][3].is_error);
        recalc = 1;
        summation(&mut sheet, (2, 2), (0, 0), (1, 1), &mut v, &mut recalc); // C3 = SUM(A1:B2)
        assert!(sheet.cells[2][2].is_error);

        // Test AVG
        average(&mut sheet, (2, 3), (0, 0), (1, 1), &mut v, &mut recalc); // D3 = AVG(A1:B2)
        assert!(sheet.cells[2][3].is_error);

        // Test MIN
        minimum(&mut sheet, (3, 2), (0, 0), (1, 1), &mut v, &mut recalc); // C4 = MIN(A1:B2)
        assert!(sheet.cells[3][2].is_error);

        // Test MAX
        maximum(&mut sheet, (3, 3), (0, 0), (1, 1), &mut v, &mut recalc); // D4 = MAX(A1:B2)
        assert!(sheet.cells[3][3].is_error);
    }
}

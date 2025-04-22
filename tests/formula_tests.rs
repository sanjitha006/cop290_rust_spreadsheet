#[cfg(test)]
mod tests {
    use cop290_rust_spreadsheet::spreadsheet::{Spreadsheet, Cell};
    use cop290_rust_spreadsheet::formula_1::*;
    use std::collections::HashSet;
    use std::collections::HashMap;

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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
        recalc=1;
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
}
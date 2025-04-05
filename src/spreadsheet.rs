fn base_26(mut x:usize)->String{
   let mut res=String::new();

   while x>0{
    x-=1;
    res.insert(0,(b'A'+((x%26) as u8)) as char);
    x/=26;
   }
   res

}


fn display_spreadsheet(sheet:&Spreadsheet){
    if !sheet.output_enabled{return;}
    
    print!("                ");

    for i in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols){
        let col_label=base_26(i+1);
        print!("{:<11}    ", col_label);
    }
    println!("\n");

    for j in sheet.scroll_row..(sheet.scroll_row + 10).min(sheet.rows) {
        print!("{:<11}     ", j + 1);
        for k in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
            if sheet.cells[j][k].is_error {
                print!("ERR            ");
            } 
            else {
                print!("{:<11}    ", sheet.cells[j][k].value);
            }
        }
        println!("\n");
    }


}

fn handle_scrolling(sheet: &mut Spreadsheet, dir:&str) {
    match dir {
        "w" => sheet.scroll_row = (sheet.scroll_row as isize - 10).max(0) as usize,
        "a" => sheet.scroll_col = (sheet.scroll_col as isize - 10).max(0) as usize,
        "d" => {if sheet.scroll_col + 20 > (sheet.cols.saturating_sub(1)) {sheet.scroll_col = (sheet.cols as isize - 10).max(sheet.scroll_col as isize) as usize;} else {sheet.scroll_col += 10; }}
        "s" => {if sheet.scroll_row + 20 > (sheet.rows.saturating_sub(1)) {sheet.scroll_row = (sheet.rows as isize - 10).max(sheet.scroll_row as isize) as usize;} else {sheet.scroll_row += 10; }}

        _ => {}
    }
 
    if sheet.output_enabled {display_spreadsheet(sheet);}
    
}


fn disable_output(sheet:&mut Spreadsheet) {
    sheet.output_enabled = false;
    
}
fn enable_output(sheet:&mut Spreadsheet) {
    sheet.output_enabled = true;
    display_spreadsheet(sheet);
}


fn scroll_to(sheet: &mut Spreadsheet, ptr: &str) {
    let mut col = 0;
    let mut row = 0;
    let mut is_row = false;

    for c in ptr.chars() {
        if c.is_ascii_alphabetic() && !is_row {
            col = col * 26 + (c as u8 - b'A' + 1) as usize;
        } else if c.is_ascii_digit() {
            is_row = true;
            row = row * 10 + (c as u8 - b'0') as usize;
        } else {
            return; // Invalid input
        }
    }

    if row >= 1 && row <= sheet.rows && col >= 1 && col <= sheet.cols {
        sheet.scroll_row = row - 1;
        sheet.scroll_col = col - 1;
    } else {
        return; // Out of sheet bounds
    }

    if sheet.output_enabled {
        display_spreadsheet(sheet);
    }
}


//testcase

#[derive(Clone)]
struct Cell {
    is_error: bool,
    value: i32,
    formulae : String,
}

struct Spreadsheet {
    output_enabled: bool,
    scroll_col: usize,
    scroll_row: usize,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<Cell>>, 
}

fn main() {
    let rows = 100;
    let cols = 100;

    // Initialize all cells with value 0 and is_error as false
    let cells = vec![
        vec![Cell { is_error: false, value: 0 }; cols];
        rows
    ];

    let mut sheet = Spreadsheet {
        output_enabled: true,
        scroll_col: 15,
        scroll_row: 15,
        cols,
        rows,
        cells,
    };

    
    scroll_to(&mut sheet,"A27");
    handle_scrolling(&mut sheet,"w");
    handle_scrolling(&mut sheet,"a");
    handle_scrolling(&mut sheet,"d");
    
}

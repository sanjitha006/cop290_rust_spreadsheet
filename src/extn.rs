use std::fs::File;
use std::io::{BufWriter, Write};
use std::io::{self, BufRead};
use crate::spreadsheet::Spreadsheet;
use crate::spreadsheet::base_26;
use crate::expression::find_row_and_column;
use crate::depend::get_adj_list;  // Changed from depend to crate::depend
    // Changed from vim to crate::vim

#[cfg(feature = "modee")]
pub fn export_to_csv(filename: &str, sheet: &Spreadsheet) -> std::io::Result<()> {
    let file = File::create(filename)?;
    let mut writer = BufWriter::new(file);

    for row in 0..sheet.rows {
        let mut line: Vec<String> = Vec::new();

        for col in 0..sheet.cols {
            let cell = &sheet.cells[row][col];
            line.push(cell.value.to_string()); // or whatever field you want to export
        }

        writeln!(writer, "{}", line.join(","))?;
    }

    println!("Spreadsheet exported successfully to {}", filename);
    Ok(())
}
#[cfg(feature = "modee")]
pub fn init_from_csv(filename: &str, sheet: &mut Spreadsheet) {
  
    let file = File::open(filename).expect("Unable to open file");
    let reader = io::BufReader::new(file);

    let mut row: usize = 0;
    for l in reader.lines() {
        let line = l.expect("Unable to read");

        let values: Vec<&str> = line.split(',').collect();
        for (col, value) in values.iter().enumerate() {
            if col < sheet.cols  && row < sheet.rows  {
                sheet.cells[row][col].value = value.parse::<i32>().unwrap_or_default();
            }
        }

        row += 1;
        if row >= sheet.rows {
            break;
        }
    }
}
#[cfg(feature = "modee")]
pub fn group_assign(formula:&str,var:&str,start:usize,stop:usize,sheet: &mut Spreadsheet, v: &mut i32){
    if start>stop {*v=0;return;}
    
    for n in start..(stop+1) {
        // Replace all instances of the loop variable with the current number
        let replaced_formula = formula.replace(var, &n.to_string());
        find_row_and_column( sheet,replaced_formula.as_str(),v);
        if *v==0 {
            return;
        }
    }
    *v=1;
}

#[cfg(feature = "modee")]
fn get_terminal_size() -> (usize, usize) {
    if let Some((width, height)) = term_size::dimensions() {
        (width, height)
    } else {
        (80, 24) // fallback
    }
}
#[cfg(feature = "modee")]
pub fn display_term(sheet: &Spreadsheet,r:usize,c:usize) {
   
    let (mut max_term_c, mut max_term_r )= get_terminal_size();
    max_term_c/=15;
    max_term_r/=4;
    if !sheet.output_enabled { return; }
    
    print!("                ");

    for i in sheet.scroll_col..(sheet.scroll_col + max_term_c).min(sheet.cols).min(c) {
        let col_label = base_26(i + 1);
        print!("{:<11}    ", col_label);
    }
    println!("\n");

    for j in sheet.scroll_row..(sheet.scroll_row + max_term_r).min(sheet.rows).min(r) {
        print!("{:<11}     ", j + 1);
        for k in sheet.scroll_col..(sheet.scroll_col + max_term_c).min(sheet.cols).min(c) {
            if sheet.cells[j][k].is_error {
                print!("ERR            ");
            } else {
                print!("{:<11}    ", sheet.cells[j][k].value);
            }
        }
        println!("\n");
    }
}



use crossterm::{terminal::{size}};


#[cfg(feature = "modee")]
pub fn display_histo(sheet: &Spreadsheet, r1: usize, c1: usize, r2: usize, c2: usize, v: &mut i32) {
    if r1 > r2 || c1 > c2 || r1<1 || c1<1 || r2>sheet.rows || c2>sheet.cols { 
        *v = 0;
        return;
    }

    let mut cells_with_values = Vec::new();

    for row in r1.min(r2)..=r1.max(r2) {
        for col in c1.min(c2)..=c1.max(c2) {
            let cell = &sheet.cells[row - 1][col - 1];
            // If cell.value is i32:
            let num = cell.value as f64;
            let cell_name = format!("{}{}", base_26(col), row);
            cells_with_values.push((cell_name, num));
        }
    }
    

    let max_value = cells_with_values.iter().map(|(_, val)| *val).fold(f64::MIN, f64::max);

    let (term_width, _) = size().unwrap_or((80, 24));
    let max_bar_width = term_width.saturating_sub(18) as usize; // leave space for labels


    for (cell_name, val) in cells_with_values {
        let bar_len = if max_value == 0.0 {
            0
        } else {
            ((val / max_value) * max_bar_width as f64).round() as usize
        };

        let bar = "▇".repeat(bar_len);
        println!("{:<6} | {:<width$} ({:.2})", cell_name, bar, val, width = max_bar_width);
    }
}
#[cfg(feature = "modee")]
pub fn print_revdep(sheet: & Spreadsheet, r: usize, c: usize) {
    if r > sheet.rows || c > sheet.cols {
        println!("Invalid cell reference.");
        return;
    }

    //let cell = &sheet.cells[r - 1][c - 1];
    println!("Dependencies for cell {}{}:", base_26(c), r);
    if let Some(dep_map) = sheet.dependencies.get(&(r - 1 as usize, c - 1 as usize)) {
    for &(dep_r, dep_c) in dep_map.keys() {
        // println!("{} {}",dep_c,dep_r);
        println!("{}{}", base_26(dep_c + 1), dep_r + 1);
    }
} else {
    println!("No dependencies found.");
}
}
pub fn formula_gen(r: usize, c: usize, formula: (usize, (i32, usize), (i32, usize))) -> String {
    let (symbol, (b, col1), (d, col2)) = formula;

    //let _cell = format!("{}{}", base_26(c), r + 1); // just to note where this formula lives if needed

    match symbol {
        1 => format!("{}{} = CELL({}{})", base_26(c), r + 1, base_26(col1), b + 1),
        2 => format!("{}{} = {}", base_26(c), r + 1, b),
        3 => format!("{}{} = MIN({}{}:{}{})", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        4 => format!("{}{} = MAX({}{}:{}{})", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        5 => format!("{}{} = SUM({}{}:{}{})", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        6 => format!("{}{} = AVG({}{}:{}{})", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        7 => format!("{}{} = STDEV({}{}:{}{})", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        8 => format!("{}{} = SLEEP({}{},{})", base_26(c), r + 1, base_26(col1), b + 1, d),
        9 => format!("{}{} = {}+{}", base_26(c), r + 1, b, d),
        10 => format!("{}{} = {}+{}{}", base_26(c), r + 1, b, base_26(col2), d + 1),
        11 => format!("{}{} = {}{}+{}", base_26(c), r + 1, base_26(col1), b + 1, d),
        12 => format!("{}{} = {}{}+{}{}", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        13 => format!("{}{} = {}-{}", base_26(c), r + 1, b, d),
        14 => format!("{}{} = {}-{}{}", base_26(c), r + 1, b, base_26(col2), d + 1),
        15 => format!("{}{} = {}{}-{}", base_26(c), r + 1, base_26(col1), b + 1, d),
        16 => format!("{}{} = {}{}-{}{}", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        17 => format!("{}{} = {}*{}", base_26(c), r + 1, b, d),
        18 => format!("{}{} = {}*{}{}", base_26(c), r + 1, b, base_26(col2), d + 1),
        19 => format!("{}{} = {}{}*{}", base_26(c), r + 1, base_26(col1), b + 1, d),
        20 => format!("{}{} = {}{}*{}{}", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        21 => format!("{}{} = {}/{}", base_26(c), r + 1, b, d),
        22 => format!("{}{} = {}/{}{}", base_26(c), r + 1, b, base_26(col2), d + 1),
        23 => format!("{}{} = {}{} / {}", base_26(c), r + 1, base_26(col1), b + 1, d),
        24 => format!("{}{} = {}{} / {}{}", base_26(c), r + 1, base_26(col1), b + 1, base_26(col2), d + 1),
        _ => format!("{}{} = UNKNOWN", base_26(c), r + 1),
    }
}    
#[cfg(feature = "modee")]
pub fn print_dep(sheet: & Spreadsheet, r: usize, c: usize) {
    if r > sheet.rows || c > sheet.cols {
        println!("Invalid cell reference.");
        return;
    }

    println!("Dependencies for cell {}{}:", base_26(c), r);
    let adj_list = get_adj_list(sheet, r - 1 as usize, c - 1 as usize);  // Added missing semicolon
    if !adj_list.is_empty() {
        for &(r1, c1) in &adj_list {
            println!("{}{}", base_26(c1 + 1), r1 + 1);
        }
    } else {
        println!("No dependencies found.");
    }
}
#[cfg(feature = "modee")]
pub fn disp_val(sheet: &Spreadsheet, r: usize, c: usize) {
    if r > sheet.rows || c > sheet.cols {
        println!("Invalid cell reference.");
        return;
    }

    let cell = &sheet.cells[r - 1][c - 1];
    if cell.is_error {
        println!("ERR");
    } else {
        println!("{}", cell.value);
    }
}
#[cfg(feature = "modee")]
pub fn disp_val_range(sheet: &Spreadsheet, r1: usize, c1: usize, r2: usize, c2: usize,v: &mut i32) {
    // println!("{}",3);
    if r1 > r2 || c1 > c2 || r1<1 || c1<1 || r2>sheet.rows || c2>sheet.cols { 
        *v = 0;
        return;
    }

    for row in r1..=r2 {
        for col in c1..=c2 {
            let cell = &sheet.cells[row - 1][col - 1];
            if cell.is_error {
                print!("ERR ");
            } else {
                print!("{} ", cell.value);
            }
        }
        println!();
    }
}
#[cfg(feature = "modee")]
pub fn disp_formula(sheet: &Spreadsheet, r: usize, c: usize) {
    if r > sheet.rows || c > sheet.cols {
        println!("Invalid cell reference.");
        return;
    }

    match sheet.formulas.get(&(r - 1, c - 1)) {
        Some(formula_data) => {
            let formula_string = formula_gen(r, c, *formula_data);  // Changed from formulae_gen to formula_gen
            println!("{}", formula_string);
        },
        None => println!("No formula found.")
    }
}
#[cfg(feature = "modee")]
pub fn disp_formula_range(sheet: & Spreadsheet, r1: usize, c1: usize, r2: usize, c2: usize,v : & mut i32) {
    if r1 > r2 || c1 > c2 || r1<1 || c1<1 || r2>sheet.rows || c2>sheet.cols {
        *v = 0; 
        return;
        
    }

    for row in r1.min(r2)..=r1.max(r2) {
        for col in c1.min(c2)..=c1.max(c2) {
            match sheet.formulas.get(&(row - 1, col - 1)) {
                Some(formula_data) => {
                    let formula_string = formula_gen(row, col, *formula_data);  // Changed from formulae_gen to formula_gen
                    print!("{} ", formula_string);
                },
                None => print!("No formula found. "),
            }
        }
        println!();
    }
}
use crossterm::style::Stylize;
#[cfg(feature = "modee")]
pub fn highlight(sheet: & Spreadsheet) {
    // let  r  = sheet.scroll_row;
    // let  c  = sheet.scroll_col;
    let highlight = &sheet.recalcs;
    // for i in r..(r+10).min(sheet.rows) {
    //     for j in c..(c+10).min(sheet.cols) {
    //         if highlight.contains(&(i,j)) {
    //             if sheet.cells[i][j].is_error==true {
    //                 print!("{:<11} ", format!("{:?}","ERR").on_red());
    //             }else {
    //                 print!("{:<11} ", format!("{:?<11}",sheet.cells[i][j].value).on_green());
    //             }
    //         }else{
    //             if sheet.cells[i][j].is_error==true {
    //                 print!("ERR           ");
    //             }else {
    //                 print!("{:<11} ", sheet.cells[i][j].value);
    //             }
                
    //         }
    //     }
    //     println!();
    // }
    // println!();
    if !sheet.output_enabled {
        return;
    }

    print!("                ");

    for i in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
        let col_label = base_26(i + 1);
        print!("{:<11}    ", col_label);
    }
    println!();

    for j in sheet.scroll_row..(sheet.scroll_row + 10).min(sheet.rows) {
        print!("{:<11} ", j + 1);
        for k in sheet.scroll_col..(sheet.scroll_col + 10).min(sheet.cols) {
            if highlight.contains(&(j,k)) {
                if sheet.cells[j][k].is_error==true {
                    print!("{:<11} ", format!("{:<11}","ERR").on_red());
                }else {
                    print!("{:<11} ", format!("{:<11}",sheet.cells[j][k].value).on_green());
                }
            }else{
                if sheet.cells[j][k].is_error==true {
                    print!("ERR            ");
                }else {
                    print!("{:<11} ", sheet.cells[j][k].value);
                }
            }
        // if sheet.cells[i][j].is_error==true {
            //                 print!("{:<11} ", format!("{:?}","ERR").on_red());
            //             }else {
            //                 print!("{:<11} ", format!("{:?<11}",sheet.cells[i][j].value).on_green());
            //             }
            //         }else{
            //             if sheet.cells[i][j].is_error==true {
            //                 print!("ERR           ");
            //             }else {
            //                 print!("{:<11} ", sheet.cells[i][j].value);
            //             }

        }
        println!();
    }
}

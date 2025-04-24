// use std::env;
// use std::io::{self, Write};
// use std::time::Instant;
// mod spreadsheet;
// // Add the following line to expose formula.rs:
// mod depend;
// mod expression; // <-- added to link with expression.rs
// mod formula_1; // <-- added to link with depend.rs

// #[cfg(feature = "modev")]
// mod vim;              // use std::collections::(BTreeSet,HashMap);

// #[cfg(feature = "modee")]
// mod extn;
// // use crate::spreadsheet::Spreadsheet; // fixed scope issue
// use crate::expression::*;

// #[cfg(feature = "modee")]
// use crate::depend::check_and_print_cycle;


// #[cfg(feature = "modee")]
// use crate::extn::*;

// #[cfg(feature = "modev")]
// use vim::vim_main;


// const MAX_ROWS: i32 = 999;
// const MAX_COLS: i32 = 18278;


// fn main() {
//     //let start = Instant::now();
//     let args: Vec<String> = env::args().collect();
//     let argc = args.len();
  


//     // let mut is_vim=0;
//     // #[cfg(feature = "modee")]
//     // {
//     // let mut is_extn=0;}

//     // if argc==4 && args[1]=="-vim" {
//     //     //println!("hey vim mode");
//     //     is_vim=1;
//     //     rows = args[2].parse().expect("Invalid number for rows");
//     //     cols= args[3].parse().expect("Invalid number for columns");
//     // }

    
//     // else if argc==4 && args[1]=="-extn"{
//     //     is_extn=1;
//     //     rows = args[2].parse().expect("Invalid number for rows");
//     //     cols= args[3].parse().expect("Invalid number for columns");

//     // }
//     // else if argc != 3 {
//     //     println!("Usage: cargo run R C\n");
//     //     return;
//     // }
//     // else{
//     //     rows = args[1].parse().expect("Invalid number for rows");
//     //     cols = args[2].parse().expect("Invalid number for columns");
//     // }
    
//     if argc != 3 {
//         println!("Usage: cargo run [--features <feature>] -- <rows> <columns>");
//         return;
//     }
    
//     let rows = args[1].parse().expect("Invalid number for rows");
//     let cols = args[2].parse().expect("Invalid number for columns");
//     if !(1..=MAX_ROWS).contains(&rows) || !(1..=MAX_COLS).contains(&cols) {
//         println!("Invalidsheet size.\n");
//         return;
//     }

//     // Initialize spreadsheet using provided rows and cols
//     let r = rows as usize;
//     let c = cols as usize;
    
//     // Initialize spreadsheet using new constructor
//     let mut sheet = spreadsheet::Spreadsheet::new(r, c);
//     #[cfg(feature = "modev")]{
        
//         vim_main(&mut sheet);
//         return;
//     } 

//     #[cfg(any(feature = "moden", feature = "modee"))]{
//         // Initial display
//         spreadsheet::display_spreadsheet(&sheet);
//         let time_taken = start.elapsed().as_secs_f64();
//         print!("[{:.1}] (ok) > ", time_taken);

//         // Interactive command loop (C-style)
//         // let mut v = 1;
//         loop {
//             // Display prompt based on v's value

//             let mut v = 1; // restore v
//             io::stdout().flush().unwrap();

//             let mut command = String::new();
//             io::stdin().read_line(&mut command).unwrap();
//             let command = command.trim_end(); // Remove newline

//             if command == "q" {
//                 // println!("Exiting...");
//                 break;
//             }

//             let start = Instant::now();

//             // Process command similar to execute_command() in C
//             let parts: Vec<&str> = command.split_whitespace().collect();
//             if parts.is_empty() {
//                 continue;
//             }
            
//             match parts[0] {
//                 "scroll_to" if parts.len() == 2 => {
//                     spreadsheet::scroll_to(&mut sheet, parts[1], &mut v);
//                     spreadsheet::display_spreadsheet(&sheet);
//                 }
//                 "w" | "a" | "s" | "d" => {
//                     spreadsheet::handle_scrolling(&mut sheet, parts[0]);
//                 }
//                 // "display" => {
//                 //     spreadsheet::display_spreadsheet(&sheet);
//                 // },
//                 "disable_output" => {
//                     spreadsheet::disable_output(&mut sheet);
//                     // println!("Output disabled.");
//                 }
//                 "enable_output" => {
//                     spreadsheet::enable_output(&mut sheet);
//                     // println!("Output enabled.");
//                 }
                
//                 //extn start
//                 #[cfg(feature = "modee")]
//                 "ECSV" if parts.len() == 2  =>{
//                     if let Err(e) = export_to_csv(parts[1], &sheet) {
//                         println!("Error exporting to CSV: {}", e);
//                     }
//                 },
//                 #[cfg(feature = "modee")]
//                 "H" => {
//                     highlight(& sheet);
//                 }
//                 #[cfg(feature = "modee")]
//                 "PRINT_REVDEP" if parts.len() == 2  => {
//                     let cell = parts[1];
//                     if let Some((row, col, _)) = find_r_c(0, cell,r,c) {
//                         //println!("{} {}",row,col);
//                         print_revdep(&sheet, row, col);
//                     } else {
//                         v=0;
//                         spreadsheet::display_spreadsheet(&sheet);
//                     }
//                 },
//                 #[cfg(feature = "modee")]
//                 "PRINT_DEP" if parts.len() == 2  => {
//                     let cell = parts[1];
//                     if let Some((row, col, _)) = find_r_c(0, cell,r,c) {
//                         //println!("{} {}",row,col);
//                         print_dep(&sheet, row, col);
//                     } else {
//                         v=0;
//                         spreadsheet::display_spreadsheet(&sheet);
//                     }
//                 },
//                 // "ECSV" if parts.len() == 2  =>{
//                 // export_to_csv(parts[1],&sheet );
//                 // },
//                 #[cfg(feature = "modee")]
//                 "ICSV" if parts.len() == 2  => {
//                     init_from_csv(parts[1],&mut sheet );
//                     spreadsheet::display_spreadsheet(&sheet);
//                 },
//                 #[cfg(feature = "modee")]
//                 _ if parts[0].starts_with("FOR(") && parts[0].contains(")DO(") && parts[0].ends_with(")")  => {
//                     if let Some((for_part, formula_part)) = parts[0].strip_prefix("FOR(")
//                                                                 .and_then(|s| s.split_once(")DO(")) {
//                         let formula = formula_part.strip_suffix(")").unwrap_or(formula_part);
//                         let loop_args: Vec<&str> = for_part.split(',').collect();
//                         if loop_args.len() == 3 {
//                             let var = loop_args[0];
//                             let start = loop_args[1].parse::<i32>().unwrap_or(0);
//                             let stop = loop_args[2].parse::<i32>().unwrap_or(0);
                        
//                             group_assign(formula, var, start as usize, stop as usize, &mut sheet,&mut v);
                            
//                             spreadsheet::display_spreadsheet(&sheet);
//                         } else {
//                             v=0;
//                         }
//                     } else {
//                         v=0;
//                     }
//                 },
//                 #[cfg(feature = "modee")]
//                 "PRINT()" =>{
//                     display_term(&sheet,sheet.rows,sheet.cols);
//                 },
//                 #[cfg(feature = "modee")]
//                 _ if command.starts_with("PRINT(") && command.ends_with(")")  => {
//                     let inner = &command["PRINT(".len()..command.len() - 1]; // removes "PRINT(" and ")"
//                     if let Some((row_str, col_str)) = inner.split_once(',') {
//                         if let (Ok(row), Ok(col)) = (row_str.trim().parse::<usize>(), col_str.trim().parse::<usize>()) {
//                             display_term(&sheet,row,col); // ✅ Call your target function
//                         } else {
//                             v=0;
//                             spreadsheet::display_spreadsheet(&sheet);
//                             //println!("Invalid row or column number in PRINT command.");
//                         }
//                     } else {
//                         v=0;
//                         spreadsheet::display_spreadsheet(&sheet);
//                         //println!("Invalid format. Use PRINT(row,col)");
//                     }
//                 },
//                 #[cfg(feature = "modee")]
//                 _ if command.starts_with("HISTO(") && command.ends_with(")")  => {
//                     let inner = &command["HISTO(".len()..command.len()-1]; // Extract inside of HISTO(...)
//                     if let Some((start_cell, end_cell)) = inner.split_once(':') {
//                         if let (Some((r1, c1, _)), Some((r2, c2, _))) = (find_r_c(0, start_cell,r,c), find_r_c(0, end_cell,r,c)) {
//                             // Valid cells, call histogram display
//                             display_histo(&sheet, r1, c1, r2, c2,&mut v);
//                             if v==0 {
//                                 spreadsheet::display_spreadsheet(&sheet);
//                             }
//                         }
                    
//                     }
                
//                 }
                
//                 #[cfg(feature = "modee")]
//                 "check_formula" if parts.len()==3 =>{
//                     let cell1 = parts[1];
//                     let cell2 = parts[2];
//                     if let Some((row1, col1, _)) = find_r_c(0, cell1,r,c) {
//                         if let Some((row2, col2, _)) = find_r_c(0, cell2,r,c) {
//                             // let path = vec![];
//                             check_and_print_cycle(&sheet, row1, col1, row2, col2);
//                         } else {
//                             println!("Invalid cell reference: {}", cell2);
//                         }
//                     }else{
//                         println!("Invalid cell reference: {}", cell1);
//                     } 
//                 }
//                 #[cfg(feature = "modee")]
//                 _ if command.starts_with("DISP_VAL(") && command.ends_with(")")  => {
//                     let inner = &command["DISP_VAL(".len()..command.len()-1]; // Extract inside of HISTO(...)
//                     if let Some((start_cell, end_cell)) = inner.split_once(':') {
//                         if let (Some((r1, c1, _)), Some((r2, c2, _))) = (find_r_c(0, start_cell,r,c), find_r_c(0, end_cell,r,c)) {
//                             // Valid cells, call histogram display
//                             // println!("{}",34);
//                             disp_val_range(&sheet, r1, c1, r2, c2,&mut v);
//                             if v==0 {
//                                 spreadsheet::display_spreadsheet(&sheet); 
//                             }
//                         }
//                         else{
//                             v=0;
//                             println!("Invalid range in DISP_VAL command.");
//                             spreadsheet::display_spreadsheet(&sheet);
//                         }
                    
//                     }
                
//                 }
//                 #[cfg(feature = "modee")]
//                 _ if command.starts_with("DISP_FORM(") && command.ends_with(")")  => {
//                     let inner = &command["DISP_FORM(".len()..command.len()-1]; // Extract inside of HISTO(...)
//                     if let Some((start_cell, end_cell)) = inner.split_once(':') {
//                         if let (Some((r1, c1, _)), Some((r2, c2, _))) = (find_r_c(0, start_cell,r,c), find_r_c(0, end_cell,r,c)) {
//                             // Valid cells, call histogram display
//                             disp_formula_range(&sheet, r1, c1, r2, c2,&mut v);
//                             if v==0 {
//                                 spreadsheet::display_spreadsheet(&sheet);
//                             }
//                         }
                    
//                     }
                
//                 }

//                 //extn end


//                 _ => {
//                     find_row_and_column(&mut sheet, command, &mut v);
//                     spreadsheet::display_spreadsheet(&sheet);
//                 }
//             }

//             let time_taken = start.elapsed().as_secs_f64();
//             // println!("[{:.1}]", time_taken);
//             if v == 1 {
//                 print!("[{:.1}] (ok) > ", time_taken);
//             } else if v == 0 {
//                 print!("[{:.1}] (unrecognized cmd) > ", time_taken);
//             } else {
//                 print!("[{:.1}] (Invalid range) > ", time_taken);
//             }
//         }
       
//     } 


// }

#[cfg(any(feature = "modee", feature = "moden",feature="modev"))]
use std::env;

#[cfg(any(feature = "modee", feature = "moden"))]
use std::io::{self, Write};

#[cfg(any(feature = "modee", feature = "moden"))]

use std::time::Instant;


mod spreadsheet;
// Add the following line to expose formula.rs:
mod depend;
mod expression; // <-- added to link with expression.rs
mod formula_1; // <-- added to link with depend.rs
mod extn;
mod vim;
const MAX_ROWS: i32 = 999;
const MAX_COLS: i32 = 18278;

fn main(){
    #[cfg(feature = "moden")]
    main_n();

    #[cfg(feature = "modee")]
    main_e();

    #[cfg(feature = "modev")]
    main_v();

    #[cfg(not(any(feature = "moden", feature = "modee", feature = "modev")))]
    main_n();


}
#[cfg(feature = "moden")]
fn main_n() {
    use crate::expression::find_row_and_column;
    let args: Vec<String> = env::args().collect();
    let argc = args.len();
    let start = Instant::now();
    if argc != 3 {
        println!("Usage: cargo run [--features <feature>] -- <rows> <columns>");
        return;
    }
    let rows = args[1].parse().expect("Invalid number for rows");
    let cols = args[2].parse().expect("Invalid number for columns");
    if !(1..=MAX_ROWS).contains(&rows) || !(1..=MAX_COLS).contains(&cols) {
        println!("Invalidsheet size.\n");
        return;
    }
    // Initialize spreadsheet using provided rows and cols
    let r = rows as usize;
    let c = cols as usize;
    
    // Initialize spreadsheet using new constructor
    let mut sheet = spreadsheet::Spreadsheet::new(r, c);
    spreadsheet::display_spreadsheet(&sheet);
        let time_taken = start.elapsed().as_secs_f64();
        print!("[{:.1}] (ok) > ", time_taken);

        // Interactive command loop (C-style)
        // let mut v = 1;
        loop {
            // Display prompt based on v's value

            let mut v = 1; // restore v
            io::stdout().flush().unwrap();

            let mut command = String::new();
            io::stdin().read_line(&mut command).unwrap();
            let command = command.trim_end(); // Remove newline

            if command == "q" {
                // println!("Exiting...");
                break;
            }

            let start = Instant::now();

            // Process command similar to execute_command() in C
            let parts: Vec<&str> = command.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            
            match parts[0] {
                "scroll_to" if parts.len() == 2 => {
                    spreadsheet::scroll_to(&mut sheet, parts[1], &mut v);
                    spreadsheet::display_spreadsheet(&sheet);
                }
                "w" | "a" | "s" | "d" => {
                    spreadsheet::handle_scrolling(&mut sheet, parts[0]);
                }
                // "display" => {
                //     spreadsheet::display_spreadsheet(&sheet);
                // },
                "disable_output" => {
                    spreadsheet::disable_output(&mut sheet);
                    // println!("Output disabled.");
                }
                "enable_output" => {
                    spreadsheet::enable_output(&mut sheet);
                    // println!("Output enabled.");
                }
                _ => {
                    find_row_and_column(&mut sheet, command, &mut v);
                    spreadsheet::display_spreadsheet(&sheet);
                }
            }
            let time_taken = start.elapsed().as_secs_f64();
            // println!("[{:.1}]", time_taken);
            if v == 1 {
                print!("[{:.1}] (ok) > ", time_taken);
            } else if v == 0 {
                print!("[{:.1}] (unrecognized cmd) > ", time_taken);
            } else {
                print!("[{:.1}] (Invalid range) > ", time_taken);
            }
        }
   
}

#[cfg(feature = "modee")]
fn main_e() {
   
    use crate::depend::check_and_print_cycle;
    use crate::expression::*;
    use crate::extn::*;
    
    use crate::expression::find_row_and_column;
    let args: Vec<String> = env::args().collect();
    let argc = args.len();
    let start = Instant::now();
    if argc != 3 {
        println!("Usage: cargo run [--features <feature>] -- <rows> <columns>");
        return;
    }
    let rows = args[1].parse().expect("Invalid number for rows");
    let cols = args[2].parse().expect("Invalid number for columns");
    if !(1..=MAX_ROWS).contains(&rows) || !(1..=MAX_COLS).contains(&cols) {
        println!("Invalidsheet size.\n");
        return;
    }
    // Initialize spreadsheet using provided rows and cols
    let r = rows as usize;
    let c = cols as usize;
    
    // Initialize spreadsheet using new constructor
    let mut sheet = spreadsheet::Spreadsheet::new(r, c);
    spreadsheet::display_spreadsheet(&sheet);
        let time_taken = start.elapsed().as_secs_f64();
        print!("[{:.1}] (ok) > ", time_taken);

        // Interactive command loop (C-style)
        // let mut v = 1;
        loop {
            // Display prompt based on v's value

            let mut v = 1; // restore v
            io::stdout().flush().unwrap();

            let mut command = String::new();
            io::stdin().read_line(&mut command).unwrap();
            let command = command.trim_end(); // Remove newline

            if command == "q" {
                // println!("Exiting...");
                break;
            }

            let start = Instant::now();

            // Process command similar to execute_command() in C
            let parts: Vec<&str> = command.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            
            #[cfg(feature = "modee")]
            match parts[0] {
                "scroll_to" if parts.len() == 2 => {
                    spreadsheet::scroll_to(&mut sheet, parts[1], &mut v);
                    spreadsheet::display_spreadsheet(&sheet);
                }
                "w" | "a" | "s" | "d" => {
                    spreadsheet::handle_scrolling(&mut sheet, parts[0]);
                }
                // "display" => {
                //     spreadsheet::display_spreadsheet(&sheet);
                // },
                "disable_output" => {
                    spreadsheet::disable_output(&mut sheet);
                    // println!("Output disabled.");
                }
                "enable_output" => {
                    spreadsheet::enable_output(&mut sheet);
                    // println!("Output enabled.");
                }

                #[cfg(feature = "modee")]
                "ECSV" if parts.len() == 2  =>{
                    if let Err(e) = export_to_csv(parts[1], &sheet) {
                        println!("Error exporting to CSV: {}", e);
                    }
                },
                #[cfg(feature = "modee")]
                "H" => {
                    highlight(& sheet);
                }
                #[cfg(feature = "modee")]
                "PRINT_REVDEP" if parts.len() == 2  => {
                    let cell = parts[1];
                    if let Some((row, col, _)) = find_r_c(0, cell,r,c) {
                        //println!("{} {}",row,col);
                        print_revdep(&sheet, row, col);
                    } else {
                        v=0;
                        spreadsheet::display_spreadsheet(&sheet);
                    }
                },
                #[cfg(feature = "modee")]
                "PRINT_DEP" if parts.len() == 2  => {
                    let cell = parts[1];
                    if let Some((row, col, _)) = find_r_c(0, cell,r,c) {
                        //println!("{} {}",row,col);
                        print_dep(&sheet, row, col);
                    } else {
                        v=0;
                        spreadsheet::display_spreadsheet(&sheet);
                    }
                },
                // "ECSV" if parts.len() == 2  =>{
                // export_to_csv(parts[1],&sheet );
                // },
                
                #[cfg(feature = "modee")]
                "ICSV" if parts.len() == 2  => {
                    init_from_csv(parts[1],&mut sheet );
                    spreadsheet::display_spreadsheet(&sheet);
                },

                #[cfg(feature = "modee")]
                _ if parts[0].starts_with("FOR(") && parts[0].contains(")DO(") && parts[0].ends_with(")")  => {
                    if let Some((for_part, formula_part)) = parts[0].strip_prefix("FOR(")
                                                                .and_then(|s| s.split_once(")DO(")) {
                        let formula = formula_part.strip_suffix(")").unwrap_or(formula_part);
                        let loop_args: Vec<&str> = for_part.split(',').collect();
                        if loop_args.len() == 3 {
                            let var = loop_args[0];
                            let start = loop_args[1].parse::<i32>().unwrap_or(0);
                            let stop = loop_args[2].parse::<i32>().unwrap_or(0);
                        
                            group_assign(formula, var, start as usize, stop as usize, &mut sheet,&mut v);
                            
                            spreadsheet::display_spreadsheet(&sheet);
                        } else {
                            v=0;
                        }
                    } else {
                        v=0;
                    }
                },
              
                #[cfg(feature = "modee")]
                "PRINT()" =>{
                    display_term(&sheet,sheet.rows,sheet.cols);
                },

                #[cfg(feature = "modee")]
                _ if command.starts_with("PRINT(") && command.ends_with(")")  => {
                    let inner = &command["PRINT(".len()..command.len() - 1]; // removes "PRINT(" and ")"
                    if let Some((row_str, col_str)) = inner.split_once(',') {
                        if let (Ok(row), Ok(col)) = (row_str.trim().parse::<usize>(), col_str.trim().parse::<usize>()) {
                            display_term(&sheet,row,col); // ✅ Call your target function
                        } else {
                            v=0;
                            spreadsheet::display_spreadsheet(&sheet);
                            //println!("Invalid row or column number in PRINT command.");
                        }
                    } else {
                        v=0;
                        spreadsheet::display_spreadsheet(&sheet);
                        //println!("Invalid format. Use PRINT(row,col)");
                    }
                },
                #[cfg(feature = "modee")]
                _ if command.starts_with("HISTO(") && command.ends_with(")")  => {
                    let inner = &command["HISTO(".len()..command.len()-1]; // Extract inside of HISTO(...)
                    if let Some((start_cell, end_cell)) = inner.split_once(':') {
                        if let (Some((r1, c1, _)), Some((r2, c2, _))) = (find_r_c(0, start_cell,r,c), find_r_c(0, end_cell,r,c)) {
                            // Valid cells, call histogram display
                            display_histo(&sheet, r1, c1, r2, c2,&mut v);
                            if v==0 {
                                spreadsheet::display_spreadsheet(&sheet);
                            }
                        }
                    
                    }
                
                }
                
                #[cfg(feature = "modee")]
                "check_formula" if parts.len()==3 =>{
                    let cell1 = parts[1];
                    let cell2 = parts[2];
                    if let Some((row1, col1, _)) = find_r_c(0, cell1,r,c) {
                        if let Some((row2, col2, _)) = find_r_c(0, cell2,r,c) {
                            // let path = vec![];
                            check_and_print_cycle(&sheet, row1, col1, row2, col2);
                        } else {
                            println!("Invalid cell reference: {}", cell2);
                        }
                    }else{
                        println!("Invalid cell reference: {}", cell1);
                    } 
                }
                #[cfg(feature = "modee")]
                _ if command.starts_with("DISP_VAL(") && command.ends_with(")")  => {
                    let inner = &command["DISP_VAL(".len()..command.len()-1]; // Extract inside of HISTO(...)
                    if let Some((start_cell, end_cell)) = inner.split_once(':') {
                        if let (Some((r1, c1, _)), Some((r2, c2, _))) = (find_r_c(0, start_cell,r,c), find_r_c(0, end_cell,r,c)) {
                            // Valid cells, call histogram display
                            // println!("{}",34);
                            disp_val_range(&sheet, r1, c1, r2, c2,&mut v);
                            if v==0 {
                                spreadsheet::display_spreadsheet(&sheet); 
                            }
                        }
                        else{
                            v=0;
                            println!("Invalid range in DISP_VAL command.");
                            spreadsheet::display_spreadsheet(&sheet);
                        }
                    
                    }
                
                }
                #[cfg(feature = "modee")]
                _ if command.starts_with("DISP_FORM(") && command.ends_with(")")  => {
                    let inner = &command["DISP_FORM(".len()..command.len()-1]; // Extract inside of HISTO(...)
                    if let Some((start_cell, end_cell)) = inner.split_once(':') {
                        if let (Some((r1, c1, _)), Some((r2, c2, _))) = (find_r_c(0, start_cell,r,c), find_r_c(0, end_cell,r,c)) {
                            // Valid cells, call histogram display
                            disp_formula_range(&sheet, r1, c1, r2, c2,&mut v);
                            if v==0 {
                                spreadsheet::display_spreadsheet(&sheet);
                            }
                        }
                    
                    }
                
                }

                //extn end


                _ => {
                    find_row_and_column(&mut sheet, command, &mut v);
                    spreadsheet::display_spreadsheet(&sheet);
                }
            
            }
            let time_taken = start.elapsed().as_secs_f64();
            // println!("[{:.1}]", time_taken);
            if v == 1 {
                print!("[{:.1}] (ok) > ", time_taken);
            } else if v == 0 {
                print!("[{:.1}] (unrecognized cmd) > ", time_taken);
            } else {
                print!("[{:.1}] (Invalid range) > ", time_taken);
            }
        }

}
        

#[cfg(feature = "modev")]
fn main_v() {
   
    use vim::vim_main;
    let args: Vec<String> = env::args().collect();
    let argc = args.len();
    if argc != 3 {
        println!("Usage: cargo run [--features <feature>] -- <rows> <columns>");
        return;
    }
    let rows = args[1].parse().expect("Invalid number for rows");
    let cols = args[2].parse().expect("Invalid number for columns");
    if !(1..=MAX_ROWS).contains(&rows) || !(1..=MAX_COLS).contains(&cols) {
        println!("Invalidsheet size.\n");
        return;
    }
    // Initialize spreadsheet using provided rows and cols
    let r = rows as usize;
    let c = cols as usize;
    
    // Initialize spreadsheet using new constructor
    let mut sheet = spreadsheet::Spreadsheet::new(r, c);
    sheet.scroll_row=0;sheet.scroll_col=0;sheet.output_enabled=false;
    vim_main(&mut sheet);
    
}





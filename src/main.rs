use std::env;
use std::io::{self, Write};
use std::time::Instant;
mod spreadsheet;
// Add the following line to expose formula.rs:
mod depend;
mod expression; // <-- added to link with expression.rs
mod formula_1; // <-- added to link with depend.rs
use std::collections::BTreeSet;
mod vim;
// use crate::spreadsheet::Spreadsheet; // fixed scope issue
use crate::expression::*;
use vim::vim_main;
const MAX_ROWS: i32 = 999;
const MAX_COLS: i32 = 18278;

fn main() {
    let start = Instant::now();
    let args: Vec<String> = env::args().collect();
    let argc = args.len();
    let mut rows:i32;
    let mut cols:i32;
    let mut is_vim=0;
    if argc==4 && args[1]=="-vim" {
        println!("hey vim mode");
        is_vim=1;
        rows = args[2].parse().expect("Invalid number for rows");
        cols= args[3].parse().expect("Invalid number for columns");
    }
    else if argc != 3 {
        println!("Usage: cargo run R C\n");
        return;
    }
    else{
        rows = args[1].parse().expect("Invalid number for rows");
        cols = args[2].parse().expect("Invalid number for columns");
    }
    // println!("Rows: {}, Cols: {}", rows, cols);
    // if rows < 1 || rows > MAX_ROWS || cols < 1 || cols > MAX_COLS {
    if !(1..=MAX_ROWS).contains(&rows) || !(1..=MAX_COLS).contains(&cols) {
        println!("Invalid sheet size.\n");
        return;
    }

    // Initialize spreadsheet using provided rows and cols
    let r = rows as usize;
    let c = cols as usize;
    // Create the 2D vector of cells with all fields initialized.
    let cells = (0..r)
        .map(|_| {
            (0..c)
                .map(|_| spreadsheet::Cell {
                    is_error: false,
                    value: 0,
                    formula: String::new(),
                    adj: BTreeSet::new(),
                    radj: BTreeSet::new(),
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut sheet = spreadsheet::Spreadsheet {
        output_enabled: true,
        scroll_col: 0,
        scroll_row: 0,
        cols: c,
        rows: r,
        cells,
    };
    if(is_vim==0){
        // Initial display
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

    else{
        vim_main(&mut sheet);
    }
}

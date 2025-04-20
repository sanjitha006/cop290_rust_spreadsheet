use crate::spreadsheet::*;
use crate::expression::*;
use crate::formula_1::*;
use std::io::{stdout, Write};
use crossterm::{
    cursor, queue,
    event::{read, Event, KeyCode, KeyEvent},
    style::{Color, Print, ResetColor, SetBackgroundColor},
    terminal::{Clear, ClearType,EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand, QueueableCommand,
};


pub fn vim_main(sheet: &mut Spreadsheet) {
    let mut stdout = stdout();
    let mut cur_row = 0;
    let mut cur_col = 0;
    let mut origin_col=0;
    let mut origin_row=0;
    let mut last_key_time = std::time::Instant::now();

    
    // Enable raw mode to prevent terminal from echoing characters
    crossterm::terminal::enable_raw_mode().unwrap();
    
    stdout.execute(Clear(ClearType::All)).unwrap();
    stdout.execute(EnterAlternateScreen).unwrap();
    stdout.execute(crossterm::cursor::Hide).unwrap();
    
    loop {
        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
        display_sheet(sheet, cur_row, cur_col, &mut stdout,origin_row,origin_col);
        stdout.flush().unwrap();

        if let Event::Key(KeyEvent { code, .. }) = read().unwrap() {
            // Simple debouncing - ignore keypresses that are too close together
            let now = std::time::Instant::now();
            if now.duration_since(last_key_time).as_millis() < 10 {
                continue; 
            }
            last_key_time = now;
            
            match code {
                KeyCode::Char('q') => break,
                KeyCode::Char('h') => {
                                        if(cur_col==origin_col){
                                            if(cur_col>0){
                                                cur_col-=1;origin_col-=1;
                                            }
                                        }
                                        else{
                                            if(cur_col>0){
                                                cur_col-=1;
                                            }
                                        }
                                      },
                KeyCode::Char('l') => {if(cur_col<(((sheet.cols).min(origin_col+10))-1)){
                                            cur_col+=1;
                                        }
                                        else{
                                            if cur_col < sheet.cols-1 { cur_col += 1;origin_col+=1; }
                                            
                                        }
                                     },
                KeyCode::Char('j') => {if(cur_row<(((sheet.rows).min(origin_row+10))-1)){
                                        cur_row+=1;
                                    }
                                    else{
                                        if cur_row < sheet.rows-1 { cur_row += 1;origin_row+=1; }
                                        
                                    }
                                },
                KeyCode::Char('k') => {
                                        if(cur_row==origin_row){
                                            if(cur_row>0){
                                                cur_row-=1;origin_row-=1;
                                            }
                                        }
                                        else{
                                            if(cur_row>0){
                                                cur_row-=1;
                                            }
                                        }
                                    },

                KeyCode::Char(':') => {
                    stdout.write_all(b"\x1b[2K").unwrap(); // Clear entire line
                    stdout.write_all(b"\x1b[G").unwrap();  // Move cursor to start
                    stdout.write_all(b":").unwrap();   
                    
                    stdout.flush().unwrap();

                    let mut command = String::new();
                    let mut exit_command_mode = false;
                    
                    while !exit_command_mode {
                        if let Event::Key(KeyEvent { code, .. }) = read().unwrap() {
                            let now = std::time::Instant::now();
                            if now.duration_since(last_key_time).as_millis() < 10 {
                                continue; 
                            }
                            last_key_time = now;
            
                            match code {
                                
                                KeyCode::Enter => {
                                    // if command.starts_with("POPUP(") && command.ends_with(")") {
                                    //     let cell_name = &command[6..command.len() - 1]; // Extract what's inside POPUP(...)
                                    //     if let Some((row, col, _)) = find_r_c(0, cell_name, sheet.rows, sheet.cols) {
                                    //         // Clear space at bottom for popup
                                    //         let popup_y = (sheet.rows.min(origin_row+10) * 2) + 2; // Position below the spreadsheet
                                            
                                    //         queue!(
                                    //             stdout,
                                    //             cursor::MoveTo(0, popup_y as u16),
                                    //             Clear(ClearType::FromCursorDown),
                                    //             Print("╔══════════════════════════════════════════════╗\n"),
                                    //             Print("║ Formula for "),
                                    //             Print(cell_name),
                                    //             Print(":"),
                                    //             Print(" ".repeat(40 - cell_name.len())),
                                    //             Print("║\n")
                                    //         ).unwrap();
                                            
                                    //         let formula = &sheet.cells[row - 1][col - 1].formula;
                                    //         let padded = format!("{:^44}", formula);
                                    //         queue!(
                                    //             stdout,
                                    //             Print("║ "),
                                    //             Print(padded),
                                    //             Print(" ║\n"),
                                    //             Print("╚══════════════════════════════════════════════╝\n"),
                                    //             Print("Press any key to continue...") // Add this prompt
                                    //         ).unwrap();
                                            
                                    //         // Important: Flush the output to ensure everything is displayed
                                    //         stdout.flush().unwrap();
                                            
                                    //         // This is critical - create a separate blocking read that waits for any key
                                            
                                    //         let now = std::time::Instant::now();
                                    //         if now.duration_since(last_key_time).as_millis() < 10 {
                                    //             continue; 
                                    //         }
                                    //         last_key_time = now;
                                    //         // Clear the popup after key press
                                    //         if let Event::Key(_) = read().unwrap() {
                                    //             // Clear the popup area
                                    //             queue!(
                                    //                 stdout,
                                    //                 cursor::MoveTo(0, popup_y as u16),
                                    //                 Clear(ClearType::FromCursorDown)
                                    //             ).unwrap();
                                                
                                    //             // Redraw the sheet
                                    //             stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                    //             display_sheet(sheet, cur_row, cur_col, &mut stdout, origin_row, origin_col);
                                    //         }
                                            
                                    //     } else {
                                    //         // Handle invalid cell name
                                    //         // Similar code for invalid cell message
                                    //     }
                                        
                                    //     // Set exit_command_mode to true after handling the popup
                                    //     exit_command_mode = true;
                                    // }
                                    
                            
                                    
                                    //else{
                                        let mut v=1;
                                        let x=find_r_c(0,command.as_str(),sheet.rows,sheet.cols);

                                        match x {
                                            Some(tuple) => {
                                                
                                                if tuple.2 == command.len() {
                                                    cur_row = tuple.0 - 1;
                                                    cur_col = tuple.1 - 1;
                                        
                                        
                                                    if sheet.rows <= 10 || cur_row<5 {
                                                        origin_row = 0;
                                                    } 
                                                    else if cur_row > sheet.rows - (10 + 1) / 2 {
                                                        origin_row = sheet.rows - 10;
                                                    } else {
                                                        origin_row = cur_row -10 / 2;
                                                    }
                                        
                                                    if sheet.cols <=10 || cur_col<10/2 {
                                                        origin_col = 0;
                                                    } else if cur_col > sheet.cols - (10 + 1) / 2 {
                                                        origin_col = sheet.cols - 10;
                                                    } else {
                                                        origin_col = cur_col - 10/ 2;
                                                    }
                                                }
                                                else{
                                                    find_row_and_column(sheet, command.as_str(), &mut v);
                                                }
                                            }
                                            None => {}
                                        }
                                        
                                        
                                        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                        display_sheet(sheet, cur_row, cur_col, &mut stdout,origin_row,origin_col);
                                        exit_command_mode = true;
                                    //}
                                },
                                


                                KeyCode::Esc => {exit_command_mode = true;},
                                KeyCode::Char(c) => {
                                   
                                    command.push(c);

                                    stdout.write_all(b"\x1b[2K").unwrap(); // Clear entire line
                                    stdout.write_all(b"\x1b[G").unwrap();  // Move cursor to start
                                    stdout.write_all(b":").unwrap();   
                                    stdout.write_all(command.as_bytes()).unwrap(); // Write command
                                    stdout.flush().unwrap();
                                },
                                KeyCode::Backspace => {
                                    if !command.is_empty() {
                                        command.pop();
                                        
                                        //Use ANSI sequences to handle display
                                        stdout.write_all("\u{001b}[2K".as_bytes()).unwrap(); // Clear entire line

                                        stdout.write_all("\u{001b}[G".as_bytes()).unwrap();  // Move cursor to start

                                        stdout.write_all(b":").unwrap();           // Write prompt
                                        stdout.write_all(command.as_bytes()).unwrap(); // Write command
                                        stdout.flush().unwrap();
                                    }
                                },
                                _ => {}
                            }
                        }
                    }
                    
                    // Hide cursor and return to normal mode
                    stdout.execute(crossterm::cursor::Hide).unwrap();
                }
                KeyCode::Char('i') => {
                
                    stdout.execute(crossterm::cursor::Show).unwrap();
                 
                    let x_pos = (6 + (cur_col - origin_col) * 14) as u16; // ROW_LABEL_WIDTH + (cur_col - origin_col) * CELL_WIDTH
                    let y_pos = (1 + (cur_row - origin_row) * 2 + 1) as u16; // +1 for header row, +1 for content line
                  
                    stdout.execute(cursor::MoveTo(x_pos, y_pos)).unwrap();
                  
                    stdout.write_all(b"\x1b[K").unwrap(); // Clear to end of line
                    
                    let mut cell_input = sheet.cells[cur_row][cur_col].value.to_string();
                    stdout.write_all(cell_input.as_bytes()).unwrap();
                    stdout.flush().unwrap();
                
                    let mut exit_edit_mode = false;
                    while !exit_edit_mode {
                        if let Event::Key(KeyEvent { code, .. }) = read().unwrap() {
                            let now = std::time::Instant::now();
                            if now.duration_since(last_key_time).as_millis() < 10 {
                                continue; 
                            }
                            last_key_time = now;
                            match code {
                                KeyCode::Enter => {
                                    // Apply the change
                                    if let Ok(num) = cell_input.parse::<i32>() {
                                       let mut v=1;let mut r=0;
                                       assignvalue(sheet,(cur_row,cur_col),num,&mut v,&mut r);
                                       //display_sheet(sheet, cur_row, cur_col, &mut stdout,origin_row,origin_col);
                                    }
                                    exit_edit_mode = true;
                                },
                                KeyCode::Esc => {exit_edit_mode = true;},
                                KeyCode::Backspace => {
                                    if !cell_input.is_empty() {
                                        cell_input.pop();
                                        // Redisplay the cell content
                                        stdout.execute(cursor::MoveTo(x_pos, y_pos)).unwrap();
                                        stdout.write_all(b"\x1b[K").unwrap(); // Clear to end of line
                                        stdout.write_all(cell_input.as_bytes()).unwrap();
                                    }
                                },
                                KeyCode::Char(c) => {
                                    // Add character to input
                                    cell_input.push(c);
                                    stdout.write_all(&[c as u8]).unwrap();
                                },
                                
                                _ => {}
                            }
                            stdout.flush().unwrap();
                        }
                    }
                    
                    // Hide cursor and redraw sheet
                    stdout.execute(crossterm::cursor::Hide).unwrap();
                    stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                    display_sheet(sheet, cur_row, cur_col, &mut stdout, origin_row, origin_col);
                },
                
                

                
                _ => {}
            }
        }
    }
    
    stdout.execute(crossterm::cursor::Show).unwrap();
    stdout.execute(LeaveAlternateScreen).unwrap();
    crossterm::terminal::disable_raw_mode().unwrap();
}


pub fn display_sheet(sheet: &Spreadsheet, cur_row: usize, cur_col: usize, out: &mut impl Write,origin_row:usize,origin_col:usize) {
  
    const CELL_WIDTH: usize = 14; // 11 digits + 1 space for padding
    const ROW_LABEL_WIDTH: usize = 5; // Width for row numbers
    
 
    queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
    //for i in 0..sheet.cols.min(10) {
    for i in origin_col..sheet.cols.min(origin_col+10){  //change for auto resize temrinla size
        let col_label = base_26(i + 1);
        queue!(out, Print(format!("{:^width$}", col_label, width = CELL_WIDTH))).unwrap();
    }
    queue!(out, Print("\n")).unwrap();
    queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
    //for _ in 0..sheet.cols.min(10) {
    for i in origin_col..sheet.cols.min(origin_col+10){
        queue!(out, Print(format!("{}", "-".repeat(CELL_WIDTH)))).unwrap();
    }
    queue!(out, Print("\n")).unwrap();

    //for j in 0..sheet.rows.min(10) {
    for j in origin_row..sheet.rows.min(origin_row+10){
        queue!(out, Print(format!("{:<4} ", j + 1))).unwrap();
     
        //for k in 0..sheet.cols.min(10) {
        for k in origin_col..sheet.rows.min(origin_col+10){
            let cell = &sheet.cells[j][k];
            let display_value = if cell.is_error { "ERR".to_string() } else { cell.value.to_string() };
            
            // Highlight current cell
            if j == cur_row && k == cur_col {
                queue!(
                    out,
                    SetBackgroundColor(Color::Green),
                    Print(format!("{:^width$}", display_value, width = CELL_WIDTH)),
                    ResetColor
                ).unwrap();
            } else {
                queue!(out, Print(format!("{:^width$}", display_value, width = CELL_WIDTH))).unwrap();
            }
        }
        queue!(out, Print("\n")).unwrap();
        
        queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
        //for _ in 0..sheet.cols.min(10) {
        for _ in origin_col..sheet.cols.min(origin_col+10){
            queue!(out, Print(format!("{}", "-".repeat(CELL_WIDTH)))).unwrap();
        }
        queue!(out, Print("\n")).unwrap();
    }
}

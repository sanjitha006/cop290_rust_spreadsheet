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
                                    
                                    let mut v=1;
                                    find_row_and_column(sheet,command.as_str(), &mut v);
                                    
                                    stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                    display_sheet(sheet, cur_row, cur_col, &mut stdout,origin_row,origin_col);
                                    exit_command_mode = true;},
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

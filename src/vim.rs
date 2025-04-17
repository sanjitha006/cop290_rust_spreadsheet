use crate::spreadsheet::*;
use std::io::{stdout, Write};
use crossterm::{
    cursor, queue,
    event::{read, Event, KeyCode, KeyEvent},
    style::{Color, Print, ResetColor, SetBackgroundColor},
    terminal::{Clear, ClearType},
    ExecutableCommand, QueueableCommand,
};

pub fn vim_main(sheet: &Spreadsheet) {
    let mut stdout = stdout();
    let mut cur_row = 0;
    let mut cur_col = 0;
    let mut last_key_time = std::time::Instant::now();

    loop {
        // Clear screen and display
        stdout.execute(Clear(ClearType::All)).unwrap();
        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
        display_sheet(sheet, cur_row, cur_col, &mut stdout);
        stdout.flush().unwrap();

        // Wait for key press
        if let Event::Key(KeyEvent { code, .. }) = read().unwrap() {
            // Simple debouncing - ignore keypresses that are too close together
            let now = std::time::Instant::now();
            if now.duration_since(last_key_time).as_millis() < 100 {
                continue; // Skip this keypress
            }
            last_key_time = now;
            
            match code {
                KeyCode::Char('q') => break,
                KeyCode::Char('h') => if cur_col > 0 { cur_col -= 1; },
                KeyCode::Char('l') => if cur_col < sheet.cols.min(10) - 1 { cur_col += 1; },
                KeyCode::Char('k') => if cur_row > 0 { cur_row -= 1; },
                KeyCode::Char('j') => if cur_row < sheet.rows.min(10) - 1 { cur_row += 1; },
                _ => {}
            }
        }
    }
}


pub fn display_sheet(sheet: &Spreadsheet, cur_row: usize, cur_col: usize, out: &mut impl Write) {
    // Increase cell width to fit 11 digits
    const CELL_WIDTH: usize = 12; // 11 digits + 1 space for padding
    const ROW_LABEL_WIDTH: usize = 5; // Width for row numbers
    
    // Print column headers
    queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
    for i in 0..sheet.cols.min(10) {
        let col_label = base_26(i + 1);
        queue!(out, Print(format!("{:^width$}", col_label, width = CELL_WIDTH))).unwrap();
    }
    queue!(out, Print("\n")).unwrap();
    
    // Print separator line below headers
    queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
    for _ in 0..sheet.cols.min(10) {
        queue!(out, Print(format!("{}", "-".repeat(CELL_WIDTH)))).unwrap();
    }
    queue!(out, Print("\n")).unwrap();

    // Print each row
    for j in 0..sheet.rows.min(10) {
        // Row number
        queue!(out, Print(format!("{:<4} ", j + 1))).unwrap();
        
        // Print each cell in this row
        for k in 0..sheet.cols.min(10) {
            let cell = &sheet.cells[j][k];
            let display_value = if cell.is_error { "ERR".to_string() } else { cell.value.to_string() };
            
            // Highlight current cell
            if j == cur_row && k == cur_col {
                queue!(
                    out,
                    SetBackgroundColor(Color::DarkBlue),
                    Print(format!("{:^width$}", display_value, width = CELL_WIDTH)),
                    ResetColor
                ).unwrap();
            } else {
                queue!(out, Print(format!("{:^width$}", display_value, width = CELL_WIDTH))).unwrap();
            }
        }
        queue!(out, Print("\n")).unwrap();
        
        // Print separator line after each row
        queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
        for _ in 0..sheet.cols.min(10) {
            queue!(out, Print(format!("{}", "-".repeat(CELL_WIDTH)))).unwrap();
        }
        queue!(out, Print("\n")).unwrap();
    }
}

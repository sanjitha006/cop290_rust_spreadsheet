//! This module provides a Vim-like command-line interface for a spreadsheet application.
//!
//! It supports the following modes:
//!
//! - **Normal mode** (default): Navigate the sheet using `h`, `j`, `k`, `l` keys.
//! - **Command mode**: Enter by pressing `:` in normal mode. Supports commands available in normal mode plus additional ones.
//! - **Insert mode**: Enter by pressing `i` in normal mode. Allows direct input of integer values into cells.
//!
//! Features include:
//! - Sheet display and navigation
//! - Command parsing for different modes
//! - Editing cell values

#[cfg(feature = "modev")]
use crate::spreadsheet::*;

#[cfg(feature = "modev")]
use crate::expression::*;

#[cfg(feature = "modev")]
use crate::formula_1::*;

#[cfg(feature = "modev")]
use std::io::{stdout, Write};

#[cfg(feature = "modev")]
use crossterm::{
    cursor,
    event::{read, Event, KeyCode, KeyEvent},
    queue,
    style::{Color, Print, ResetColor, SetBackgroundColor},
    terminal::{Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
/// Parses keyboard inputs and handles the Vim-like mode of the spreadsheet application.
///
/// ### Normal Mode Keys:
/// - `q` : Quit  
/// - `h` / `j` / `k` / `l` : Navigate left / down / up / right  
/// - `i` : Enter insert mode  
/// - `:` : Enter command mode  
///
/// ### Command Mode Commands:
/// - `:y` : Copy current cell  
/// - `:w` : Cut current cell  
/// - `:p` : Paste to current cell  
/// - `:FOR(1,2,3)DO(A1+A2)` : Execute a FOR loop with the given expression  
/// - `:POPUP(A1)` : Show a popup displaying the contents of cell A1  
/// - `:s/old/new` : Search and replace `old` with `new`
/// - `Esc` to exit the command mode and go to normal mode
/// - `Enter` to apply the command
///
/// ### Insert Mode Commands:
/// `Enter` : to apply the value and return to normal mode
#[cfg(feature = "modev")]
pub fn vim_main(sheet: &mut Spreadsheet) {
    let mut stdout = stdout();
    let mut cur_row = 0;
    let mut cur_col = 0;
    let mut origin_col = 0;
    let mut origin_row = 0;
    let mut last_key_time = std::time::Instant::now();
    let mut copied_data: Option<(usize, usize, usize, usize)> = None;
    let mut copied_values: Vec<Vec<i32>> = Vec::new();

    crossterm::terminal::enable_raw_mode().unwrap();

    stdout.execute(Clear(ClearType::All)).unwrap();
    stdout.execute(EnterAlternateScreen).unwrap();
    stdout.execute(crossterm::cursor::Hide).unwrap();

    loop {
        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
        display_sheet(sheet, cur_row, cur_col, &mut stdout, origin_row, origin_col);
        stdout.flush().unwrap();

        if let Event::Key(KeyEvent { code, .. }) = read().unwrap() {
            let now = std::time::Instant::now();
            if now.duration_since(last_key_time).as_millis() < 10 {
                continue;
            }
            last_key_time = now;

            match code {
                KeyCode::Char('q') => break,
                KeyCode::Char('h') => {
                    if cur_col == origin_col {
                        if cur_col > 0 {
                            cur_col -= 1;
                            origin_col -= 1;
                        }
                    } else if cur_col > 0 {
                        //cur_col = cur_col - 1;
                        cur_col = cur_col.saturating_sub(1)
                    }
                }
                KeyCode::Char('l') => {
                    if cur_col < (((sheet.cols).min(origin_col + 10)) - 1) {
                        cur_col += 1;
                    } else if cur_col < sheet.cols - 1 {
                        cur_col += 1;
                        origin_col += 1;
                    }
                }
                KeyCode::Char('j') => {
                    if cur_row < (((sheet.rows).min(origin_row + 10)) - 1) {
                        cur_row += 1;
                    } else if cur_row < sheet.rows - 1 {
                        cur_row += 1;
                        origin_row += 1;
                    }
                }
                KeyCode::Char('k') => {
                    if cur_row == origin_row {
                        if cur_row > 0 {
                            cur_row -= 1;
                            origin_row -= 1;
                        }
                    } else if cur_row > 0 {
                        cur_row = cur_row.saturating_sub(1);
                    }
                }

                KeyCode::Char(':') => {
                    stdout.write_all(b"\x1b[2K").unwrap(); // Clear entire line
                    stdout.write_all(b"\x1b[G").unwrap(); // Move cursor to start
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
                                    if command.starts_with("POPUP(") && command.ends_with(")") {
                                        let cell_name = &command[6..command.len() - 1];
                                        if let Some((row, col, _)) =
                                            find_r_c(0, cell_name, sheet.rows, sheet.cols)
                                        {
                                            let popup_y = (sheet.rows.min(origin_row + 10) * 2) + 4;

                                            queue!(
                                                stdout,
                                                cursor::MoveTo(0, popup_y as u16),
                                                Clear(ClearType::FromCursorDown),
                                                Print("╔══════════════════════════════════════════════╗\n"),
                                                Print("║"),
                                                Print(format!("{:^44}", cell_name)), 
                                                Print("  ║\n"),
                                                Print("╠══════════════════════════════════════════════╣\n")  
                                            ).unwrap();

                                            let cell = &sheet.cells[row - 1][col - 1];
                                            let value_text = cell.value.to_string();

                                            let formula_text = if let Some(formula) =
                                                sheet.formulas.get(&(row - 1, col - 1))
                                            {
                                                formula_gen(row, col, *formula)
                                            } else {
                                                "not assigned".to_string() // Default formula for value 0
                                            };

                                            let value_display =
                                                format!("Value: {:.37}", value_text);
                                            queue!(
                                                stdout,
                                                Print("║"),
                                                Print(format!("{:<44}", value_display)),
                                                Print("  ║\n")
                                            )
                                            .unwrap();

                                            let formula_display =
                                                format!("Formula: {:.35}", formula_text);
                                            queue!(
                                                stdout,
                                                Print("║"),
                                                Print(format!("{:<44}", formula_display)), 
                                                Print("  ║\n"),
                                                Print("╚══════════════════════════════════════════════╝\n")
                                            ).unwrap();

                                            stdout.flush().unwrap();
                                        } else {
                                            error_msg();
                                        }
                                        exit_command_mode = true;
                                    } else if command.starts_with("FOR(")
                                        && command.contains(")DO(")
                                        && command.ends_with(")")
                                    {
                                        if let Some((for_part, formula_part)) = command
                                            .strip_prefix("FOR(")
                                            .and_then(|s| s.split_once(")DO("))
                                        {
                                            let formula = formula_part
                                                .strip_suffix(")")
                                                .unwrap_or(formula_part);
                                            let loop_args: Vec<&str> =
                                                for_part.split(',').collect();
                                            if loop_args.len() == 3 {
                                                let var = loop_args[0];
                                                let start =
                                                    loop_args[1].parse::<i32>().unwrap_or(0);
                                                let stop = loop_args[2].parse::<i32>().unwrap_or(0);
                                                let mut v = 1;
                                                group_assign_vim(
                                                    formula,
                                                    var,
                                                    start as usize,
                                                    stop as usize,
                                                    sheet,
                                                    &mut v,
                                                );

                                                if v == 0 {
                                                    error_msg();
                                                }
                                                stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                                display_sheet(
                                                    sheet,
                                                    cur_row,
                                                    cur_col,
                                                    &mut stdout,
                                                    origin_row,
                                                    origin_col,
                                                );
                                                exit_command_mode = true;
                                            }
                                        }
                                    } else if command == "y" {
                                        stdout.write_all(b"\x1b[2K").unwrap();
                                        stdout.write_all(b"\x1b[G").unwrap();
                                        stdout.write_all(b"\x1b[?25h").unwrap();
                                        stdout.write_all(b"\n").unwrap();
                                        stdout
                                            .write_all(b"Enter rows and columns to copy: ")
                                            .unwrap();
                                        stdout.flush().unwrap();

                                        let mut dimensions = String::new();
                                        let mut reading_dimensions = true;

                                        while reading_dimensions {
                                            if let Event::Key(KeyEvent { code, .. }) =
                                                read().unwrap()
                                            {
                                                let now = std::time::Instant::now();
                                                if now.duration_since(last_key_time).as_millis()
                                                    < 10
                                                {
                                                    continue;
                                                }
                                                last_key_time = now;
                                                match code {
                                                    KeyCode::Enter => {
                                                        reading_dimensions = false;
                                                    }

                                                    KeyCode::Char(c) => {
                                                        dimensions.push(c);
                                                        stdout.write_all(&[c as u8]).unwrap();
                                                        stdout.flush().unwrap();
                                                    }
                                                    KeyCode::Backspace => {
                                                        if !dimensions.is_empty() {
                                                            dimensions.pop();
                                                            stdout.write_all(b"\x08 \x08").unwrap();
                                                            stdout.flush().unwrap();
                                                        }
                                                    }
                                                    KeyCode::Esc => {
                                                        reading_dimensions = false;
                                                        exit_command_mode = true;
                                                        continue;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                        }

                                        if !exit_command_mode {
                                            let parts: Vec<&str> =
                                                dimensions.split_whitespace().collect();
                                            if parts.len() == 2 {
                                                if let (Ok(r), Ok(c)) = (
                                                    parts[0].parse::<usize>(),
                                                    parts[1].parse::<usize>(),
                                                ) {
                                                    if r > 0
                                                        && c > 0
                                                        && cur_row + r <= sheet.rows
                                                        && cur_col + c <= sheet.cols
                                                    {
                                                        copied_data =
                                                            Some((cur_row, cur_col, r, c));

                                                        copied_values = Vec::with_capacity(r);
                                                        for a in 0..r {
                                                            let mut row_vals =
                                                                Vec::with_capacity(c);
                                                            for b in 0..c {
                                                                row_vals.push(
                                                                    sheet.cells[cur_row + a]
                                                                        [cur_col + b]
                                                                        .value,
                                                                );
                                                            }
                                                            copied_values.push(row_vals);
                                                        }

                                                        stdout.write_all(b"\x1b[2K").unwrap();
                                                        stdout.write_all(b"\x1b[G").unwrap();
                                                        stdout
                                                            .write_all(
                                                                format!("Copied {}x{} range", r, c)
                                                                    .as_bytes(),
                                                            )
                                                            .unwrap();
                                                        stdout.flush().unwrap();
                                                    } else {
                                                        error_msg();
                                                    }
                                                } else {
                                                    error_msg();
                                                }
                                            }
                                        }

                                        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                        display_sheet(
                                            sheet,
                                            cur_row,
                                            cur_col,
                                            &mut stdout,
                                            origin_row,
                                            origin_col,
                                        );
                                        exit_command_mode = true;
                                    } else if command == "q" {
                                        return;
                                    } else if command == "w" {
                                        stdout.write_all(b"\x1b[2K").unwrap();
                                        stdout.write_all(b"\x1b[G").unwrap();
                                        stdout.write_all(b"\x1b[?25h").unwrap();
                                        stdout.write_all(b"\n").unwrap();
                                        stdout
                                            .write_all(b"Enter rows and columns to cut: ")
                                            .unwrap();
                                        stdout.flush().unwrap();

                                        let mut dimensions = String::new();
                                        let mut reading_dimensions = true;

                                        while reading_dimensions {
                                            if let Event::Key(KeyEvent { code, .. }) =
                                                read().unwrap()
                                            {
                                                let now = std::time::Instant::now();
                                                if now.duration_since(last_key_time).as_millis()
                                                    < 10
                                                {
                                                    continue;
                                                }
                                                last_key_time = now;
                                                match code {
                                                    KeyCode::Enter => {
                                                        reading_dimensions = false;
                                                    }

                                                    KeyCode::Char(c) => {
                                                        dimensions.push(c);
                                                        stdout.write_all(&[c as u8]).unwrap();
                                                        stdout.flush().unwrap();
                                                    }
                                                    KeyCode::Backspace => {
                                                        if !dimensions.is_empty() {
                                                            dimensions.pop();
                                                            stdout.write_all(b"\x08 \x08").unwrap();
                                                            stdout.flush().unwrap();
                                                        }
                                                    }
                                                    KeyCode::Esc => {
                                                        reading_dimensions = false;
                                                        exit_command_mode = true;
                                                        continue;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                        }

                                        if !exit_command_mode {
                                            let parts: Vec<&str> =
                                                dimensions.split_whitespace().collect();
                                            if parts.len() == 2 {
                                                if let (Ok(r), Ok(c)) = (
                                                    parts[0].parse::<usize>(),
                                                    parts[1].parse::<usize>(),
                                                ) {
                                                    if r > 0
                                                        && c > 0
                                                        && cur_row + r <= sheet.rows
                                                        && cur_col + c <= sheet.cols
                                                    {
                                                        copied_data =
                                                            Some((cur_row, cur_col, r, c));

                                                        copied_values = Vec::with_capacity(r);
                                                        for a in 0..r {
                                                            let mut row_vals =
                                                                Vec::with_capacity(c);
                                                            for b in 0..c {
                                                                row_vals.push(
                                                                    sheet.cells[cur_row + a]
                                                                        [cur_col + b]
                                                                        .value,
                                                                );
                                                                sheet.cells[cur_row + a]
                                                                    [cur_col + b]
                                                                    .value = 0;
                                                                sheet.formulas.insert(
                                                                    (cur_row + a, cur_col + b),
                                                                    (2, (0, 0), (0, 0)),
                                                                );
                                                            }
                                                            copied_values.push(row_vals);
                                                        }

                                                        stdout.write_all(b"\x1b[2K").unwrap();
                                                        stdout.write_all(b"\x1b[G").unwrap();
                                                        stdout
                                                            .write_all(
                                                                format!("Copied {}x{} range", r, c)
                                                                    .as_bytes(),
                                                            )
                                                            .unwrap();
                                                        stdout.flush().unwrap();
                                                    } else {
                                                        error_msg();
                                                    }
                                                } else {
                                                    error_msg();
                                                }
                                            }
                                        }

                                        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                        display_sheet(
                                            sheet,
                                            cur_row,
                                            cur_col,
                                            &mut stdout,
                                            origin_row,
                                            origin_col,
                                        );
                                        exit_command_mode = true;
                                    } else if command == "p" {
                                        if let Some((_src_row, _src_col, rows, cols)) = copied_data
                                        {
                                            if cur_row + rows > sheet.rows
                                                || cur_col + cols > sheet.cols
                                            {
                                                stdout.write_all(b"\x1b[2K").unwrap();
                                                stdout.write_all(b"\x1b[G").unwrap();
                                                stdout.write_all(b"Error: Paste operation would exceed sheet boundaries").unwrap();
                                                stdout.flush().unwrap();
                                            } else {
                                                for (i, row) in
                                                    copied_values.iter().enumerate().take(rows)
                                                {
                                                    for (j, &val) in
                                                        row.iter().enumerate().take(cols)
                                                    {
                                                        let pos = (cur_row + i, cur_col + j);

                                                        sheet.cells[pos.0][pos.1].value = val;

                                                        sheet
                                                            .formulas
                                                            .insert(pos, (2, (val, 0), (0, 0)));
                                                    }
                                                }

                                                stdout.write_all(b"\x1b[2K").unwrap();
                                                stdout.write_all(b"\x1b[G").unwrap();
                                                stdout
                                                    .write_all(
                                                        format!(
                                                            "Pasted {}x{} range at {}{}",
                                                            rows,
                                                            cols,
                                                            base_26(cur_col + 1),
                                                            cur_row + 1
                                                        )
                                                        .as_bytes(),
                                                    )
                                                    .unwrap();
                                                stdout.flush().unwrap();
                                            }
                                        } else {
                                            stdout.write_all(b"\x1b[2K").unwrap();
                                            stdout.write_all(b"\x1b[G").unwrap();
                                            stdout.write_all(b"Error: Nothing to paste. Use 'y' to copy first.").unwrap();
                                            stdout.flush().unwrap();
                                        }

                                        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                        display_sheet(
                                            sheet,
                                            cur_row,
                                            cur_col,
                                            &mut stdout,
                                            origin_row,
                                            origin_col,
                                        );
                                        exit_command_mode = true;
                                    } else if command.starts_with("%s/") {
                                        let parts: Vec<&str> = command.split('/').collect();
                                        if parts.len() == 3 {
                                            let old = parts[1];
                                            let new = parts[2];
                                            let (Ok(old), Ok(new)) =
                                                (old.parse::<i32>(), new.parse::<i32>())
                                            else {
                                                todo!();
                                            };
                                            for i in 0..sheet.rows {
                                                for j in 0..sheet.cols {
                                                    if sheet.cells[i][j].value == old {
                                                        sheet.cells[i][j].value = new;
                                                        sheet
                                                            .formulas
                                                            .insert((i, j), (2, (new, 0), (0, 0)));
                                                    }
                                                }
                                            }
                                        } else {
                                            error_msg();
                                        }
                                        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                        display_sheet(
                                            sheet,
                                            cur_row,
                                            cur_col,
                                            &mut stdout,
                                            origin_row,
                                            origin_col,
                                        );
                                        exit_command_mode = true;
                                    } else {
                                        let mut v = 1;
                                        let x =
                                            find_r_c(0, command.as_str(), sheet.rows, sheet.cols);

                                        if let Some(tuple) = x {
                                            if tuple.2 == command.len() {
                                                cur_row = tuple.0 - 1;
                                                cur_col = tuple.1 - 1;

                                                if sheet.rows <= 10 || cur_row < 5 {
                                                    origin_row = 0;
                                                } else if cur_row > sheet.rows - 5 {
                                                    origin_row = sheet.rows - 10;
                                                } else {
                                                    origin_row = cur_row - 5;
                                                }

                                                if sheet.cols <= 10 || cur_col < 5 {
                                                    origin_col = 0;
                                                } else if cur_col > sheet.cols - 5 {
                                                    origin_col = sheet.cols - 10;
                                                } else {
                                                    origin_col = cur_col - 5;
                                                }
                                            } else {
                                                find_row_and_column(
                                                    sheet,
                                                    command.as_str(),
                                                    &mut v,
                                                ); //formula assignmrnt
                                                if v == 0 {
                                                    error_msg();
                                                }
                                            }
                                        } else {
                                            error_msg();
                                        }

                                        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                                        display_sheet(
                                            sheet,
                                            cur_row,
                                            cur_col,
                                            &mut stdout,
                                            origin_row,
                                            origin_col,
                                        );
                                        exit_command_mode = true;
                                    }
                                }

                                KeyCode::Esc => {
                                    exit_command_mode = true;
                                }
                                KeyCode::Char(c) => {
                                    command.push(c);

                                    stdout.write_all(b"\x1b[2K").unwrap(); // Clear entire line
                                    stdout.write_all(b"\x1b[G").unwrap(); // Move cursor to start
                                    stdout.write_all(b":").unwrap();
                                    stdout.write_all(command.as_bytes()).unwrap(); // Write command
                                    stdout.flush().unwrap();
                                }
                                KeyCode::Backspace => {
                                    if !command.is_empty() {
                                        command.pop();

                                        stdout.write_all("\u{001b}[2K".as_bytes()).unwrap(); // Clear entire line

                                        stdout.write_all("\u{001b}[G".as_bytes()).unwrap(); // Move cursor to start

                                        stdout.write_all(b":").unwrap(); // Write prompt
                                        stdout.write_all(command.as_bytes()).unwrap(); // Write command
                                        stdout.flush().unwrap();
                                    }
                                }
                                _ => {}
                            }
                        }
                    }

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
                                        let mut v = 1;
                                        let mut r = 0;
                                        //sheet.formulas[cur_row,cur_col] = (2,(num,0),(0,0));

                                        assignvalue(sheet, (cur_row, cur_col), num, &mut v, &mut r);
                                        //display_sheet(sheet, cur_row, cur_col, &mut stdout,origin_row,origin_col);
                                    }
                                    exit_edit_mode = true;
                                }
                                KeyCode::Esc => {
                                    exit_edit_mode = true;
                                }
                                KeyCode::Backspace => {
                                    if !cell_input.is_empty() {
                                        cell_input.pop();
                                        // Redisplay the cell content
                                        stdout.execute(cursor::MoveTo(x_pos, y_pos)).unwrap();
                                        stdout.write_all(b"\x1b[K").unwrap(); // Clear to end of line
                                        stdout.write_all(cell_input.as_bytes()).unwrap();
                                    }
                                }
                                KeyCode::Char(c) => {
                                    // Add character to input
                                    cell_input.push(c);
                                    stdout.write_all(&[c as u8]).unwrap();
                                }

                                _ => {}
                            }
                            stdout.flush().unwrap();
                        }
                    }

                    // // Hide cursor and redraw sheet
                    stdout.execute(crossterm::cursor::Hide).unwrap();
                    stdout.execute(cursor::MoveTo(0, 0)).unwrap();
                    display_sheet(sheet, cur_row, cur_col, &mut stdout, origin_row, origin_col);
                }

                _ => {}
            }
        }
    }

    stdout.execute(crossterm::cursor::Show).unwrap();
    stdout.execute(LeaveAlternateScreen).unwrap();
    crossterm::terminal::disable_raw_mode().unwrap();
}

/// Displays the spreadsheet in a formatted manner - highlighting the current cursor placed cell.
#[cfg(feature = "modev")]
pub fn display_sheet(
    sheet: &Spreadsheet,
    cur_row: usize,
    cur_col: usize,
    out: &mut impl Write,
    origin_row: usize,
    origin_col: usize,
) {
    const CELL_WIDTH: usize = 14; // 11 digits + 1 space for padding
    const ROW_LABEL_WIDTH: usize = 5; // Width for row numbers

    queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
    //for i in 0..sheet.cols.min(10) {
    for i in origin_col..sheet.cols.min(origin_col + 10) {
        //change for auto resize temrinla size
        let col_label = base_26(i + 1);
        queue!(
            out,
            Print(format!("{:^width$}", col_label, width = CELL_WIDTH))
        )
        .unwrap();
    }
    queue!(out, Print("\n")).unwrap();
    queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
    //for _ in 0..sheet.cols.min(10) {
    for _ in origin_col..sheet.cols.min(origin_col + 10) {
        queue!(out, Print("-".repeat(CELL_WIDTH))).unwrap();
    }
    queue!(out, Print("\n")).unwrap();

    //for j in 0..sheet.rows.min(10) {
    for j in origin_row..sheet.rows.min(origin_row + 10) {
        queue!(out, Print(format!("{:<4} ", j + 1))).unwrap();

        for k in origin_col..sheet.cols.min(origin_col + 10) {
            let cell = &sheet.cells[j][k];
            let display_value = if cell.is_error {
                "ERR".to_string()
            } else {
                cell.value.to_string()
            };

            // Highlight current cell
            if j == cur_row && k == cur_col {
                queue!(
                    out,
                    SetBackgroundColor(Color::Green),
                    Print(format!("{:^width$}", display_value, width = CELL_WIDTH)),
                    ResetColor
                )
                .unwrap();
            } else {
                queue!(
                    out,
                    Print(format!("{:^width$}", display_value, width = CELL_WIDTH))
                )
                .unwrap();
            }
        }
        queue!(out, Print("\n")).unwrap();

        queue!(out, Print(" ".repeat(ROW_LABEL_WIDTH))).unwrap();
        //for _ in 0..sheet.cols.min(10) {
        for _ in origin_col..sheet.cols.min(origin_col + 10) {
            queue!(out, Print("-".repeat(CELL_WIDTH))).unwrap();
        }
        queue!(out, Print("\n")).unwrap();
    }
}

/// Generates a readable formula string to print for POPUP command.
///
/// # Arguments
/// * `r`, `c` - The coordinates of the cell.
/// * `formula` - The internal formula representation.
/// # Returns
/// * a string representing the formula ex. "A1=B1+3"
#[cfg(feature = "modev")]
pub fn formula_gen(r: usize, c: usize, formula: (usize, (i32, usize), (i32, usize))) -> String {
    let (symbol, (b, col1), (d, col2)) = formula;

    //let _cell = format!("{}{}", base_26(c), r + 1); // just to note where this formula lives if needed
    match symbol {
        1 => format!("{}{} = CELL({}{})", base_26(c), r, base_26(col1 + 1), b + 1),
        2 => format!("{}{} = {}", base_26(c), r, b),
        3 => format!(
            "{}{} = MIN({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        4 => format!(
            "{}{} = MAX({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        5 => format!(
            "{}{} = SUM({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        6 => format!(
            "{}{} = AVG({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        7 => format!(
            "{}{} = STDEV({}{}:{}{})",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        8 => {
            if d >= 0 {
                // Direct value case: SLEEP(value, return_value)
                format!("{}{} = SLEEP({})", base_26(c), r, d)
            } else {
                // Cell reference case: SLEEP(cell_reference, return_value)
                format!(
                    "{}{} = SLEEP({}{})",
                    base_26(c),
                    r,
                    base_26(col1 + 1),
                    (b + 1)
                )
            }
        }
        9 => format!("{}{} = {}+{}", base_26(c), r, b, d),
        10 => format!("{}{} = {}+{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        11 => format!("{}{} = {}{}+{}", base_26(c), r, base_26(col1 + 1), b + 1, d),
        12 => format!(
            "{}{} = {}{}+{}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        13 => format!("{}{} = {}-{}", base_26(c), r, b, d),
        14 => format!("{}{} = {}-{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        15 => format!("{}{} = {}{}-{}", base_26(c), r, base_26(col1 + 1), b + 1, d),
        16 => format!(
            "{}{} = {}{}-{}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        17 => format!("{}{} = {}*{}", base_26(c), r, b, d),
        18 => format!("{}{} = {}*{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        19 => format!("{}{} = {}{}*{}", base_26(c), r, base_26(col1 + 1), b + 1, d),
        20 => format!(
            "{}{} = {}{}*{}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1),
            d + 1
        ),
        21 => format!("{}{} = {}/{}", base_26(c), r, b, d),
        22 => format!("{}{} = {}/{}{}", base_26(c), r, b, base_26(col2 + 1), d + 1),
        23 => format!(
            "{}{} = {}{} / {}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            d
        ),
        24 => format!(
            "{}{} = {}{} / {}{}",
            base_26(c),
            r,
            base_26(col1 + 1),
            b + 1,
            base_26(col2 + 1 + 1),
            d + 1
        ),
        _ => format!("{}{} = UNKNOWN", base_26(c), r),
    }
    // match symbol {
    //     1 => format!("{}{} = {}{}", base_26(c), r , base_26(col1 + 1), b + 1),
    //     2 => format!("{}{} = {}", base_26(c), r , b),
    //     3 => format!("{}{} = MIN({}{}:{}{})", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     4 => format!("{}{} = MAX({}{}:{}{})", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     5 => format!("{}{} = SUM({}{}:{}{})", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     6 => format!("{}{} = AVG({}{}:{}{})", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     7 => format!("{}{} = STDEV({}{}:{}{})", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     8 => {
    //         if b >= 0 {
    //             // Direct value case: SLEEP(value, return_value)
    //             format!("{}{} = SLEEP({})",base_26(c),r, b+1)
    //         } else {
    //             // Cell reference case: SLEEP(cell_reference, return_value)
    //             format!("{}{} = SLEEP({}{})", base_26(c),r, base_26(col1+1), (b))
    //         }
    //     },

    //     9 => format!("{}{} = {}+{}", base_26(c), r, b, d),
    //     10 => format!("{}{} = {}+{}{}", base_26(c), r , b, base_26(col2+1), d + 1),
    //     11 => format!("{}{} = {}{}+{}", base_26(c), r , base_26(col1+1), b + 1, d+1),
    //     12 => format!("{}{} = {}{}+{}{}", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     13 => format!("{}{} = {}-{}", base_26(c), r , b, d),
    //     14 => format!("{}{} = {}-{}{}", base_26(c), r , b, base_26(col2+1), d + 1),
    //     15 => format!("{}{} = {}{}-{}", base_26(c), r , base_26(col1+1), b + 1, d+1),
    //     16 => format!("{}{} = {}{}-{}{}", base_26(c), r  , base_26(col1+1), b + 1, base_26(1+col2), d + 1),
    //     17 => format!("{}{} = {}*{}", base_26(c), r , b, d),
    //     18 => format!("{}{} = {}*{}{}", base_26(c), r , b, base_26(1+col2), d + 1),
    //     19 => format!("{}{} = {}{}*{}", base_26(c), r , base_26(1+col1), b + 1, d+1),
    //     20 => format!("{}{} = {}{}*{}{}", base_26(c), r , base_26(1+col1), b + 1, base_26(1+col2), d + 1),
    //     21 => format!("{}{} = {}/{}", base_26(c), r , b, d),
    //     22 => format!("{}{} = {}/{}{}", base_26(c), r , b, base_26(col2+1), d + 1),
    //     23 => format!("{}{} = {}{} / {}", base_26(c), r , base_26(col1+1), b + 1, d),
    //     24 => format!("{}{} = {}{} / {}{}", base_26(c), r , base_26(col1+1), b + 1, base_26(col2+1), d + 1),
    //     _ => format!("{}{} = UNKNOWN", base_26(c), r + 1),
    // }
}

/// Assigns a formula to multiple cells in a looped fashion by substituting a variable.
///
/// # Arguments
/// * `formula` - The formula string containing a loop variable.
/// * `var` - The loop variable to replace.
/// * `start` - The starting index of the loop.
/// * `stop` - The ending index of the loop.
/// * `sheet` - The spreadsheet to modify.
/// * `v` - A mutable flag set to 0 on failure.
#[cfg(feature = "modev")]
pub fn group_assign_vim(
    formula: &str,
    var: &str,
    start: usize,
    stop: usize,
    sheet: &mut Spreadsheet,
    v: &mut i32,
) {
    if stop > sheet.rows || start > sheet.rows || start > stop {
        *v = 0;
        return;
    }
    for n in start..(stop + 1) {
        // Replace all instances of the loop variable with the current number
        let replaced_formula = formula.replace(var, &n.to_string());
        find_row_and_column(sheet, replaced_formula.as_str(), v);
        if *v == 0 {
            return;
        }
    }
    *v = 1;
}

/// Function to display an error message in the terminal
/// This function clears the current line and prints the error message "unrecognised_command" in case of out of bound row/column or invalid input.
#[cfg(feature = "modev")]
pub fn error_msg() {
    stdout().write_all(b"\x1b[2K").unwrap();
    stdout().write_all(b"\x1b[G").unwrap();
    stdout()
        .write_all("unrecognised_commmand".as_bytes())
        .unwrap();
    stdout().flush().unwrap();
}

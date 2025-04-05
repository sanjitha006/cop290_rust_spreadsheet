use std::env;

const MAX_ROWS:i32=999;
const MAX_COLS:i32=18278;

fn main() {
    let args: Vec<String> = env::args().collect();
    let argc = args.len(); 

    if argc!=3{
        println!("Usage: cargo run R C\n");
        return ();
    }
    let rows: i32 = args[1].parse().expect("Invalid number for rows");
    let cols: i32 = args[2].parse().expect("Invalid number for columns");
    println!("Rows: {}, Cols: {}", rows, cols);
    if rows < 1 || rows > MAX_ROWS || cols < 1 || cols > MAX_COLS {
        println!("Invalid sheet size.\n");
        return ();
    }
}

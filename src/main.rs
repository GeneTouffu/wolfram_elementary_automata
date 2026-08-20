use std::env;

// My terminal is in dark mode but so be it

const WHITE: char = '\u{25A1}';
const BLACK: char = '\u{25A0}';

fn generate_grid(rule_number: u8, rows: u32, columns: u32) -> Vec<bool>{
    // position x,y: = grid[x + y*columns]
    let mut grid: Vec<bool> = vec![false; columns as usize * rows as usize];
    return grid;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rule_number: u8 = args[1].parse::<u8>().expect("Not a valid rule number, must be less than 256");
    let row_number: u32 = args[2].parse::<u32>().expect("Not a valid row count");
    let column_number: u32 =args[3].parse::<u32>().expect("Not a valid column count");

    let grid = generate_grid(rule_number, row_number, column_number);
    
    println!("Rule Number is {}", rule_number);
    let mut color: char;
    for y in 0..row_number{ 
        for x in 0..column_number { 
            if grid[(x + y * column_number) as usize]== false {
                color = WHITE;
            } else {
                color = BLACK;
            }
            print!("{color}");
        }
        println!(" ");
    }
    

}

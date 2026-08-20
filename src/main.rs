use rand::random_bool;
use std::env;
// My terminal is in dark mode but so be it

const WHITE: char = ' ';
const BLACK: char = '\u{2588}';

fn calculate_cell(rule_number: u8, above_cells: [bool; 3]) -> bool {
    let mut pattern: u8 = 0;

    if above_cells[0] {
        pattern += 4;
    }
    if above_cells[1] {
        pattern += 2;
    }
    if above_cells[2] {
        pattern += 1;
    }

    (rule_number >> pattern) & 1 == 1
}

fn generate_grid(rule_number: u8, rows: u32, columns: u32, random: bool) -> Vec<bool> {
    // position x,y: = grid[x + y*columns]
    let mut grid: Vec<bool> = vec![false; columns as usize * rows as usize];

    if random {
        for i in 0..columns {
            grid[i as usize] = random_bool(0.75);
        }
    } else {
        let middle: u32 = columns / 2;
        grid[middle as usize] = true;
    }

    for y in 1..rows {
        for x in 0..columns {
            let left = if x > 0 {
                grid[((x - 1) + (y - 1) * columns) as usize]
            } else {
                false
            };

            let center = grid[(x + (y - 1) * columns) as usize];

            let right = if x + 1 < columns {
                grid[((x + 1) + (y - 1) * columns) as usize]
            } else {
                false
            };

            let above_cells = [left, center, right];

            grid[(x + y * columns) as usize] = calculate_cell(rule_number, above_cells);
        }
    }
    grid
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rule_number: u8 = args[1]
        .parse::<u8>()
        .expect("Not a valid rule number, must be less than 256");
    let row_number: u32 = args[2].parse::<u32>().expect("Not a valid row count");
    let column_number: u32 = args[3].parse::<u32>().expect("Not a valid column count");
    let random: bool = args[4].parse::<bool>().expect("Not a valid boolean");

    let grid = generate_grid(rule_number, row_number, column_number, random);

    println!("Rule Number is {}", rule_number);
    let mut color: char;
    for y in 0..row_number {
        for x in 0..column_number {
            if grid[(x + (y * column_number)) as usize] == false {
                color = WHITE;
            } else {
                color = BLACK;
            }
            print!("{color}");
        }
        println!(" ");
    }
}

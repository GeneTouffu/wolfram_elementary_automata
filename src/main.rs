use std::env;

// My terminal is in dark mode but so be it

const WHITE: char = '\u{25A1}';
const BLACK: char = '\u{25A0}';


fn main() {
    let args: Vec<String> = env::args().collect();
    let rule_number: u8 = args[1].parse::<u8>().expect("Not a valid rule number, must be less than 256");
    let row_number: u8 = args[2].parse::<u8>().expect("Not a valid row count, must be less than 256");

    let mut color: char;

    for y in 0..row_number{ 
        for x in 0..8 { 
            if (x + y) % 2 == 0 {
                color = WHITE;
            } else {
                color = BLACK;
            }
            print!("{color}");
        }
        println!(" ");
    }

}

use std::env;

// My terminal is in dark mode but so be it

const WHITE: char = '\u{25A1}';
const BLACK: char = '\u{25A0}';


fn main() {
    let args: Vec<String> = env::args().collect();
    let rule_number: u8 = args[1].parse::<u8>().expect("Not a valid i8 number");


}

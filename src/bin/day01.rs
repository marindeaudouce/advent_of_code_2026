use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");

    let dial_size = 100;
    let mut pointer = 50;
    let mut solution = 0;

    for line in contents.lines() {
        let chars: Vec<char> = line.chars().collect();
        let direction: char = chars[0];
        let number = chars
            .iter()
            .filter(|elem| elem.to_digit(10).is_some())
            .fold(0, |acc, elem| acc * 10 + elem.to_digit(10).unwrap());

        for _ in 0..number {
            if direction == 'R' {
                pointer = (pointer + 1) % dial_size;
            } else {
                pointer = (pointer - 1) % dial_size;
            }
        }

        if pointer == 0 {
            solution += 1;
        }
    }
    println!("Part 1 solution is {solution}");
}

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
        let (direction, num_list) = line.split_at(1);
        let number: i32 = num_list.parse().unwrap();
        let increment = match direction {
            "L" => -number,
            "R" => number,
            _ => 0,
        };
        pointer = (pointer + increment) % dial_size;

        if pointer == 0 {
            solution += 1;
        }
    }
    println!("Part 1 solution is {solution}");
}

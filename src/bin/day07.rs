use regex::Regex;
use std::collections::HashMap;
use std::env;
use std::fs;

fn middle(a: i32, b: i32) -> i32 {
    if b >= a {
        return a + (b - a) / 2;
    } else {
        return b + (a - b) / 2;
    }
}

fn coord_to_int(coords: Vec<&str>) -> (i32, i32) {
    let first_coord = coords.first().cloned().unwrap();
    let second_coord = coords.into_iter().nth(1).unwrap();
    (
        first_coord.parse::<i32>().into_iter().next().unwrap(),
        second_coord.parse::<i32>().into_iter().next().unwrap(),
    )
}

fn find_position(instructions: HashMap<&str, &str>, location: &str) -> (i32, i32) {
    let loc = Regex::new(r"[A-Z]+").unwrap();
    let coord = Regex::new(r"[-+]?\d+").unwrap();

    let instr = instructions.get(location).unwrap();
    let all_loc: Vec<&str> = loc.find_iter(instr).map(|m| m.as_str()).collect();
    if all_loc.len() == 0 {
        let c: Vec<&str> = coord.find_iter(instr).map(|m| m.as_str()).collect();
        return coord_to_int(c);
    } else if all_loc.len() == 1 {
        let c: Vec<&str> = coord.find_iter(instr).map(|m| m.as_str()).collect();
        let offset = coord_to_int(c);
        let (x1, x2) = find_position(instructions, all_loc.first().unwrap());
        return (x1 + offset.0, x2 + offset.1);
    } else {
        let (x1, x2) = find_position(instructions.clone(), all_loc.first().clone().unwrap());
        let (y1, y2) = find_position(instructions, all_loc.into_iter().nth(1).unwrap());
        return (middle(x1, y1), middle(x2, y2));
    }
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");

    let mut input: HashMap<&str, &str> = HashMap::new();
    for line in contents.lines() {
        let (k, v) = line.split_once(" ").unwrap();
        input.insert(k, v);
    }
    let sol = find_position(input, "SHOVEL");
    println!("Solution to part 1 is {sol:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(middle(1060, 300), 680);
        assert_eq!(coord_to_int(vec!["+1060", "-1060"]), (1060, -1060));
        assert_eq!(coord_to_int(vec!["1060", "1060"]), (1060, 1060));
    }

    #[test]
    fn test_find_position() {
        let mut instructions = HashMap::new();
        instructions.insert("A", "is at 10606,13707");
        instructions.insert("B", "is +17,-161 from A");
        instructions.insert("C", "is -91,+60 from D");
        instructions.insert("E", "is at 10379,13888");
        instructions.insert("SHOVEL", "is between F and C");
        instructions.insert("F", "is at 9960,13817");
        instructions.insert("D", "is between E and B");
        assert_eq!(find_position(instructions, "SHOVEL"), (10185, 13797));
    }
}

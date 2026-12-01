use std::collections::HashSet;
use std::env;
use std::fs;

struct Thing {
    id: u32,
    total: u32,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");

    let ids: Vec<&str> = contents.trim().split('\n').collect();
    let unique_ids: HashSet<&str> = HashSet::from_iter(ids.clone());
    let mut things: Vec<Thing> = unique_ids
        .iter()
        .map(|id| Thing {
            id: id.parse().unwrap(),
            total: ids.iter().filter(|&n| *n == *id).count() as u32,
        })
        .collect();
    things.sort_by(|a, b| b.total.cmp(&a.total));
    let solution1 = &things[0].id * &things[1].id * &things[2].id;
    let t_len = things.len();
    let solution2 = &things[t_len - 1].id * &things[t_len - 2].id * &things[t_len - 3].id;
    println!("Solution part 1 is {solution1}, part 2 is {solution2}");
}

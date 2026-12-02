use std::env;
use std::fs;

fn reorder(contents: String) -> String {
    let pattern = "rvbgyo";
    let mut colors: Vec<char> = contents.chars().collect();
    colors.sort_by_key(|k| pattern.find(*k).unwrap_or(0));
    return colors.iter().collect::<String>();
}

fn compute_distance(contents: String) -> i32 {
    let pattern = "roygbv";
    let colors = contents.chars();
    let mut total_dist = 0;
    let mut old_pos = pattern.find('r').unwrap_or(0) as i32;
    for c in colors {
        let new_pos = pattern.find(c).unwrap_or(0) as i32;
        let abs_dist = new_pos - old_pos;
        let dist;
        if abs_dist == 0 {
            dist = 6;
        } else if abs_dist < 0 {
            dist = 6 + abs_dist;
        } else {
            dist = abs_dist;
        }
        old_pos = new_pos;
        total_dist += dist;
    }
    return total_dist;
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");
    let total_dist = compute_distance(contents.clone());
    println!("Part 1: {total_dist:?}");
    let reordered_dist = compute_distance(reorder(contents));
    println!("Part 2: {reordered_dist:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(compute_distance("obbvb".to_string()), 16);
        assert_eq!(compute_distance("roygbv".to_string()), 11);
        assert_eq!(compute_distance("vbgyor".to_string()), 30);
        assert_eq!(compute_distance("vvvvvv".to_string()), 35);
        assert_eq!(compute_distance(reorder("vrvbvg".to_string())), 33);
        assert_eq!(compute_distance(reorder("groovyyoyo".to_string())), 55);
        assert_eq!(
            compute_distance(reorder("roygbvroybgvroygbv".to_string())),
            103
        );
    }

    #[test]
    fn test_reorder() {
        assert_eq!(reorder("rybryb".to_string()), "rrbbyy");
        assert_eq!(reorder("vrvbvg".to_string()), "rvvvbg");
    }
}

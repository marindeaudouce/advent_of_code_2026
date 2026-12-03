use itertools::Itertools;
use std::env;
use std::fs;

fn get_tree_indexes(input: Vec<char>) -> Vec<u32> {
    // https://stackoverflow.com/questions/71406140/get-all-the-indexes-that-fulfill-a-condition-in-a-vector
    input
        .iter()
        .enumerate()
        .filter(|(_, x)| **x == '#')
        .map(|(idx, _)| idx as u32)
        .collect()
}

fn part1(input: Vec<char>, lines: u32) -> u32 {
    let index = get_tree_indexes(input);
    let combi = index
        .iter()
        .combinations(2)
        .filter(|c| (*c[1] - *c[0]) < lines && *c[1] % lines > *c[0] % lines)
        .combinations(2)
        .filter(|c| *c[0][1] - *c[0][0] == *c[1][1] - *c[1][0])
        .filter(|c| *c[0][0] + (*c[0][1] - *c[0][0]) * lines == *c[1][0])
        .count();
    return combi as u32;
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");

    let lines = contents.lines().count() as u32;
    let elem: Vec<char> = contents.replace('\n', "").chars().collect();
    let sol1 = part1(elem, lines);
    println!("Square number is {sol1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1("#...#...............#...#".chars().collect_vec(), 5),
            1
        );
        assert_eq!(
            part1(".#..#...........#..#.....".chars().collect_vec(), 5),
            1
        );
        assert_eq!(
            part1("...........##...##.......".chars().collect_vec(), 5),
            1
        );
        assert_eq!(
            part1("#.###.##.###.##.#.#..##.#".chars().collect_vec(), 5),
            1
        );
        assert_eq!(part1("#..#.##..##.#..#".chars().collect_vec(), 4), 2);
        assert_eq!(
            part1("#...#.......#.#.....#.#.#".chars().collect_vec(), 5),
            2
        );
        assert_eq!(
            part1("#...#.......#.#.....#.#.#".chars().collect_vec(), 5),
            2
        );
        assert_eq!(
            part1(
                "#...#...........#...#.......#...#...........#...#"
                    .chars()
                    .collect_vec(),
                7
            ),
            2
        );
        assert_eq!(
            part1(".##...##.#.....#.##...##.".chars().collect_vec(), 5),
            2
        );
        assert_eq!(
            part1("#.#.#.....#.#.#.....#.#.#.".chars().collect_vec(), 5),
            5
        );
        assert_eq!(
            part1("#########################".chars().collect_vec(), 5),
            30
        );
    }
}

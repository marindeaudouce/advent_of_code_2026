use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

fn parse_connections(input: Vec<&str>) -> HashMap<u32, HashSet<u32>> {
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();
    for i in input {
        let key: u32 = i.split("-").next().unwrap().parse().unwrap_or(0);
        let val = i
            .split("-")
            .nth(1)
            .unwrap()
            .split(",")
            .map(|value| value.parse::<u32>().unwrap_or(0))
            .collect::<HashSet<u32>>();
        connections
            .entry(key)
            .and_modify(|v| {
                v.extend(val.clone());
            })
            .or_insert(val.clone());
        let key_set = HashSet::from([key]);
        for v in val {
            connections
                .entry(v)
                .and_modify(|k| {
                    k.insert(key);
                })
                .or_insert(key_set.clone());
        }
    }
    connections
}

fn reduce_nodes(input: HashMap<u32, HashSet<u32>>) -> HashMap<u32, HashSet<u32>> {
    let mut new_map: HashMap<u32, HashSet<u32>> = input.clone();
    for (node, connections) in input {
        if connections.len() <= 3 {
            new_map.remove(&node);
            for conn in connections {
                new_map.entry(conn).and_modify(|v| {
                    v.remove(&node);
                });
            }
        }
    }
    new_map
}

fn part1(input: Vec<&str>) -> u32 {
    let mut connections = parse_connections(input);
    while connections.len() > 1 {
        connections = reduce_nodes(connections);
    }
    *connections.keys().next().unwrap()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");

    let input = contents.lines().collect::<Vec<&str>>();
    let sol1 = part1(input);
    println!("Solution part1 is {sol1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(
            part1(vec![
                "7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"
            ]),
            6
        );
    }

    #[test]
    fn test2() {
        assert_eq!(
            part1(vec![
                "7-8",
                "6-9,8",
                "1-4,6",
                "5-7,6,2",
                "9-2,4",
                "3-1",
                "8-3",
                "19-14,17",
                "17-3,19,11",
                "11-1,17,25",
                "25-4,11,24",
                "24-25,16",
                "16-4,20,24",
                "20-13,9,16",
                "13-2,20,22",
                "22-13,15",
                "15-2,21,22",
                "21-5,12,15",
                "12-7,21,23",
                "23-12,18",
                "18-7,23,10",
                "10-8,18,14",
                "14-3,10,19"
            ]),
            6
        );
    }
}

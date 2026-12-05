use std::env;
use std::fs;

fn compute_button_combi(combi: Vec<&str>) -> i32 {
    let mut res: i32 = 0;
    for op in combi.clone().into_iter() {
        if op.bytes().all(|b| b.is_ascii_digit()) {
            let num: i32 = op.parse().unwrap();
            res = res * 10 + num;
        } else if op.starts_with("*") {
            let num: i32 = op.replace("*", "").parse().unwrap();
            res = res * num;
        } else if op.starts_with("/") {
            let num: i32 = op.replace("/", "").parse().unwrap();
            res = res / num;
        } else if op == "oct" {
            let s = format!("{:o}", res);
            res = s.parse().unwrap();
        } else if op == "bksp" {
            if res < 10 {
                res = 0;
            } else {
                res = res / 10;
            }
        } else {
            let conv = op.replace("->", "").chars().collect::<Vec<char>>();
            let s = format!("{}", res).replace(conv[0], &conv[1].to_string());
            res = s.parse().unwrap();
        }
    }
    println!("{combi:?} give {res}");
    res
}

fn part1(input: String) -> i32 {
    let bindings = input.replace('[', "").replace(']', "");
    let operations = bindings.split(' ').collect::<Vec<&str>>();
    let mut vec: Vec<i32> = Vec::new();
    for op1 in operations.clone() {
        let res = compute_button_combi(vec![op1]);
        if !vec.contains(&res) {
            vec.push(res);
        }
        for op2 in operations.clone() {
            let res = compute_button_combi(vec![op1, op2]);
            if !vec.contains(&res) {
                vec.push(res);
            }
            for op3 in operations.clone() {
                let res = compute_button_combi(vec![op1, op2, op3]);
                if !vec.contains(&res) {
                    vec.push(res);
                }
            }
        }
    }
    println!("{vec:?}");
    vec.iter().sum()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path).expect("Failed to parse input file");

    let sol1 = part1(contents);
    println!("Solution part1 is {sol1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()), 4268);
    }
}

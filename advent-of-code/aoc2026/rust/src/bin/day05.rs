use std::collections::HashSet;

fn main() {
    let input = aoc_utils::read_input_to_string("../input/05.txt");
    let input = input.strip_prefix('[').unwrap();
    let input = input.strip_suffix(']').unwrap();
    let parts = input.split("] [");

    let mut operations = vec![];
    for op in parts {
        operations.push(Operation(op.to_owned()));
    }

    let mut results = HashSet::new();
    results.insert(0);

    for _ in 0..3 {
        let mut new_results = HashSet::new();
        for r in &results {
            new_results.extend(try_all(*r, &operations));
        }
        results.extend(new_results);
    }
    println!("{}", results.iter().sum::<u64>());

    for _ in 0..20 {
        let mut new_results = HashSet::new();
        for r in &results {
            new_results.extend(try_all(*r, &operations));
        }
        results.extend(new_results);
    }
    println!("{}", results.iter().sum::<u64>());
}

fn try_all(current: u64, operations: &[Operation]) -> HashSet<u64> {
    operations.iter().map(|op| op.execute(current)).collect()
}

struct Operation(String);

impl Operation {
    pub fn execute(&self, current: u64) -> u64 {
        let result = if self.0 == "bksp" {
            bksp(current)
        } else if self.0 == "oct" {
            oct(current)
        } else if self.0.contains('*') {
            let operand = self
                .0
                .chars()
                .skip(1)
                .collect::<String>()
                .parse::<u64>()
                .unwrap();
            mul(current, operand)
        } else if self.0.contains('/') {
            let operand = self
                .0
                .chars()
                .skip(1)
                .collect::<String>()
                .parse::<u64>()
                .unwrap();
            div(current, operand)
        } else if self.0.contains('>') {
            let (a, b) = self.0.split_once("->").unwrap();
            replace(
                current,
                a.chars().next().unwrap(),
                b.chars().next().unwrap(),
            )
        } else {
            press(current, self.0.parse().unwrap())
        };
        if result <= 9999 { result } else { current }
    }
}

fn press(current: u64, operand: u64) -> u64 {
    current * 10 + operand
}

fn mul(current: u64, operand: u64) -> u64 {
    current * operand
}

fn div(current: u64, operand: u64) -> u64 {
    current / operand
}

fn replace(current: u64, a: char, b: char) -> u64 {
    current
        .to_string()
        .chars()
        .map(|c| if c == a { b } else { c })
        .collect::<String>()
        .parse()
        .unwrap()
}

fn oct(mut current: u64) -> u64 {
    if current == 0 {
        return current;
    }
    let mut result = vec![];
    while current > 0 {
        let c = (current % 8).to_string().chars().next().unwrap();
        result.push(c);
        current /= 8;
    }
    result
        .into_iter()
        .rev()
        .collect::<String>()
        .parse()
        .unwrap()
}

fn bksp(current: u64) -> u64 {
    current / 10
}

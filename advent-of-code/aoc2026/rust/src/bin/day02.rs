use std::collections::HashMap;

use counter::Counter;

fn main() {
    let program = aoc_utils::read_input_to_string("../input/02.txt");
    part1(&program);
    part2(&program);
}

fn part1(program: &str) {
    let mut current = 'r';
    let mut result = 0;
    for c in program.chars() {
        result += len(current, c);
        current = c;
    }
    println!("{result}");
}

fn part2(program: &str) {
    let counter = program.chars().collect::<Counter<_>>();
    let mut result = *counter.get(&'r').unwrap_or(&0) * 6;
    let mut current = 'r';
    for c in "vbgyo".chars() {
        if let Some(&x) = counter.get(&c) {
            result += (x - 1) * 6 + len(current, c);
            current = c;
        }
    }
    println!("{result}");
}
fn len(source: char, dest: char) -> usize {
    let pattern = "roygbv";
    let n = pattern.len();
    let mut map = HashMap::new();
    for (i, c) in pattern.chars().enumerate() {
        map.insert(c, i);
    }
    let mut result = (n + map[&dest] - map[&source]) % n;
    if result == 0 {
        result = n;
    }
    result
}

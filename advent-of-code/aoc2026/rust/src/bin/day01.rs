use counter::Counter;

fn main() {
    let ids = aoc_utils::read_input_to_lines("../input/01.txt")
        .iter()
        .map(|x| x.parse::<i64>().unwrap())
        .collect::<Counter<_>>();

    let result: i64 = ids
        .k_most_common_ordered(3)
        .iter()
        .map(|entry| entry.0)
        .product();

    let result2: i64 = ids
        .most_common()
        .iter()
        .map(|entry| entry.0)
        .rev()
        .take(3)
        .product();

    println!("{}", result);
    println!("{}", result2);
}

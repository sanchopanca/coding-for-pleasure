fn main() {
    println!("{}", check("rrooror", "r?oo?o?"));

    let barcodes = aoc_utils::read_input_to_lines("../input/04.txt");

    let mut sum = 0;
    for barcode in barcodes {
        sum += brute_force(&barcode);
    }
    println!("{sum}");
}

fn brute_force(code: &str) -> usize {
    let n = code.len();
    for i in 0u32..=u32::from_str_radix(&"5".repeat(n), 6).unwrap() {
        let program = into_color_base6(i);
        if check(&program, code) {
            return program.len();
        }
        let program = into_color_base6_alt(i);
        if check(&program, code) {
            return program.len();
        }

        // println!("{}", into_color_base6(i));
    }
    println!("{code}");
    unreachable!()
}

fn into_color_base6(mut n: u32) -> String {
    let alphabet = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut result = vec![];
    loop {
        let digit = n % 6;
        result.push(alphabet[digit as usize]);
        n /= 6;
        if n == 0 {
            break;
        }
    }
    result.into_iter().rev().collect::<String>()
}

fn into_color_base6_alt(mut n: u32) -> String {
    let alphabet = ['o', 'y', 'g', 'b', 'v', 'r'];
    let mut result = vec![];
    loop {
        let digit = n % 6;
        result.push(alphabet[digit as usize]);
        n /= 6;
        if n == 0 {
            break;
        }
    }
    result.into_iter().rev().collect::<String>()
}

fn check(program: &str, code: &str) -> bool {
    let program = program.chars().collect::<Vec<_>>();
    let mut result = String::new();
    let mut ip = 0;
    while result.len() < code.len() {
        result.push(program[ip]);
        ip = (ip + 1) % program.len();
    }
    let code = code.chars().collect::<Vec<_>>();
    let result = result.chars().collect::<Vec<_>>();
    for i in 0..code.len() {
        if code[i] == '?' {
            continue;
        }
        if result[i] == code[i] {
            continue;
        }
        return false;
    }
    true
}

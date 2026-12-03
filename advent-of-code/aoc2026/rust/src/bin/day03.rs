fn main() {
    let forest = aoc_utils::read_input_to_char_vectors("../input/03.txt");

    let n = forest.len();
    let m = forest[0].len();

    let max_square = n.min(m);

    let mut result = 0;
    let mut result2 = 0;
    for size in 2..=max_square {
        for i in 0..=n - size {
            for j in 0..=m - size {
                if has_trees_in_corners(&forest, (i, j), size) {
                    result += 1;
                }
                result2 += has_trees_in_corners_rotated(&forest, (i, j), size);
            }
        }
    }

    println!("{result}");
    println!("{result2}");
}

fn has_trees_in_corners(forest: &[Vec<char>], origin: (usize, usize), size: usize) -> bool {
    let (x, y) = origin;
    let offset = size - 1;
    has_trees_at(
        forest,
        (
            (x, y),
            (x + offset, y),
            (x, y + offset),
            (x + offset, y + offset),
        ),
    )
}

fn has_trees_in_corners_rotated(
    forest: &[Vec<char>],
    origin: (usize, usize),
    size: usize,
) -> usize {
    let mut count = 0;
    let offset = size - 1;
    let (x, y) = origin;
    let top = (x, y);
    let right = (x + offset, y);
    let bottom = (x + offset, y + offset);
    let left = (x, y + offset);
    for step in 0..(size - 1) {
        let new_top = (top.0 + step, top.1);
        let new_right = (right.0, right.1 + step);
        let new_bottom = (bottom.0 - step, bottom.1);
        let new_left = (left.0, left.1 - step);
        if has_trees_at(forest, (new_top, new_right, new_bottom, new_left)) {
            count += 1;
        }
    }

    count
}

fn has_trees_at(
    forest: &[Vec<char>],
    points: (
        (usize, usize),
        (usize, usize),
        (usize, usize),
        (usize, usize),
    ),
) -> bool {
    let (p1, p2, p3, p4) = points;
    if forest[p1.0][p1.1] != '#' {
        return false;
    }
    forest[p1.0][p1.1] == forest[p2.0][p2.1]
        && forest[p3.0][p3.1] == forest[p4.0][p4.1]
        && forest[p1.0][p1.1] == forest[p4.0][p4.1]
}

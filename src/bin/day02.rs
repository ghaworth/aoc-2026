use std::fs;

fn colour(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unexpected character {c}"),
    }
}

fn part1(input: &str) -> u64 {
    todo!()
}

fn part2(input: &str) -> u64 {
    todo!()
}

fn main() {
    // Cargo supplies the package root and this binary's name at compile time,
    // so src/bin/day07.rs reads inputs/day07.txt wherever you run it from.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/",
        env!("CARGO_BIN_NAME"),
        ".txt"
    );
    let input = fs::read_to_string(path).unwrap_or_else(|e| panic!("couldn't read {path}: {e}"));

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Worked example from the puzzle text.
    const EXAMPLE: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0); // expected answer from the puzzle text
    }
}

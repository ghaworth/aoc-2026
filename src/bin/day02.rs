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

fn distance(from: usize, to: usize) -> u64 {
    let steps = ((to + 6 - from) % 6) as u64;
    if steps == 0 {
        6
    } else {
        steps
    }
}

fn part1(input: &str) -> u64 {
    let mut current_colour = 0;
    let mut total: u64 = 0;

    for instruction in input.trim().chars() {
        let target = colour(instruction);
        total += distance(current_colour, target);
        current_colour = target;
    }

    total
}

fn part2(input: &str) -> u64 {
    let mut current_colour = 0;
    let mut total: u64 = 0;
    let mut colour_counters: [u32; 6] = [0; 6];

    for instruction in input.trim().chars() {
        colour_counters[colour(instruction)] += 1;
    }

    for _ in 0..input.trim().len() {
        let mut candidate = current_colour;
        while colour_counters[candidate] == 0 {
            candidate = (candidate + 5) % 6;
        }
        total += distance(current_colour, candidate);
        colour_counters[candidate] -= 1;
        current_colour = candidate;
    }

    total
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

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }
}

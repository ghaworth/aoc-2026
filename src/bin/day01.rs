use std::fs;

fn part1(input: &str) -> usize {
    let mut counters: [u32; 997] = [0; 997];
    for line in input.lines() {
        let id = line.parse::<usize>().unwrap();
        counters[id] += 1;
    }

    let mut id_counts = counters
        .into_iter()
        .enumerate()
        .collect::<Vec<(usize, u32)>>();
    id_counts.sort_by_key(|p| p.1);

    let mut total = 1;
    for id in id_counts.iter().rev().take(3) {
        total *= id.0;
    }

    total
}

fn part2(input: &str) -> usize {
    let mut counters: [u32; 997] = [0; 997];
    for line in input.lines() {
        let id = line.parse::<usize>().unwrap();
        counters[id] += 1;
    }

    let mut id_counts = counters
        .into_iter()
        .enumerate()
        .filter(|p| p.1 != 0)
        .collect::<Vec<(usize, u32)>>();
    id_counts.sort_by_key(|p| p.1);

    let mut total = 1;
    for id in id_counts.iter().take(3) {
        total *= id.0;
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

    // Worked example from the puzzle text.
    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276); // expected answer from the puzzle text
    }
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}

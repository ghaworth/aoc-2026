use std::fs;

fn part1(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut square_count: u64 = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'#' {
                for s in 1..(rows - r).min(cols - c) {
                    if grid[r][c + s] == b'#'
                        && grid[r + s][c] == b'#'
                        && grid[r + s][c + s] == b'#'
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn is_tree(grid: &[&[u8]], r: i64, c: i64) -> bool {
    let rows = grid.len() as i64;
    let cols = grid[0].len() as i64;

    if r >= rows || r < 0 || c >= cols || c < 0 {
        return false;
    }
    grid[r as usize][c as usize] == b'#'
}

fn part2(input: &str) -> u64 {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let max = rows.max(cols);
    let mut square_count: u64 = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'#' {
                for a in 0..max {
                    // a ≥ 0
                    for b in 1..max {
                        // b ≥ 1
                        let (r, c, a, b) = (r as i64, c as i64, a as i64, b as i64);
                        if is_tree(&grid, r + a, c + b)
                            && is_tree(&grid, r + a + b, c + b - a)
                            && is_tree(&grid, r + b, c - a)
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    square_count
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
    fn part1_examples() {
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
    }
}

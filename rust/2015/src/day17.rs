use std::num::ParseIntError;

use itertools::Itertools;

const REQUIRED_SIZE: usize = 150;

fn generator(input: &str) -> Result<Vec<usize>, ParseIntError> {
    input.lines().map(str::parse).collect()
}

fn solve(input: &[usize]) -> (usize, usize) {
    let mut total = 0;
    let mut min_len = usize::MAX;
    let mut min_count = 0;

    for len in 1..input.len() {
        for combo in input.iter().combinations(len) {
            if combo.iter().copied().sum::<usize>() == REQUIRED_SIZE {
                total += 1;
                if len < min_len {
                    min_len = len;
                    min_count = 1;
                } else if len == min_len {
                    min_count += 1;
                }
            }
        }
    }

    (total, min_count)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

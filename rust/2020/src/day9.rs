use anyhow::{Context, Result};
use itertools::Itertools;

const PREAMBLE_SIZE: usize = 25;

fn generator(input: &str) -> Result<Vec<u64>> {
    input
        .lines()
        .map(|line| {
            line.parse::<u64>()
                .with_context(|| format!("Failed to parse number: '{}'", line))
        })
        .collect()
}

fn solve(input: &[u64]) -> Result<(u64, u64)> {
    let p1 = input
        .windows(PREAMBLE_SIZE + 1)
        .find_map(|window| {
            let sum = window[PREAMBLE_SIZE];
            let found = window[0..PREAMBLE_SIZE]
                .iter()
                .combinations(2)
                .any(|numbers| numbers.iter().copied().sum::<u64>() == sum);
            if found { None } else { Some(sum) }
        })
        .context("No invalid number found")?;

    let answer = (2..input.len())
        .map(|n| input.windows(n))
        .find_map(|mut windows| windows.find(|window| window.iter().copied().sum::<u64>() == p1))
        .context("No contiguous range found")?;

    let (min, max) = answer
        .iter()
        .copied()
        .minmax()
        .into_option()
        .context("Failed to find min/max in range")?;

    Ok((p1, min + max))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

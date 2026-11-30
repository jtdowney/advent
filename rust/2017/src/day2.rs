use std::num::ParseIntError;

use itertools::Itertools;

fn generator(input: &str) -> Result<Vec<Vec<u32>>, ParseIntError> {
    input
        .lines()
        .map(|line| line.split_whitespace().map(|n| n.parse()).collect())
        .collect()
}

fn part1(input: &[Vec<u32>]) -> u32 {
    input
        .iter()
        .map(|row| {
            let (min, max) = row.iter().minmax().into_option().unwrap();
            max - min
        })
        .sum()
}

fn part2(input: &[Vec<u32>]) -> u32 {
    input
        .iter()
        .map(|row| {
            row.iter()
                .permutations(2)
                .find(|p| p[0] % p[1] == 0)
                .map(|p| p[0] / p[1])
                .unwrap_or_default()
        })
        .sum()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

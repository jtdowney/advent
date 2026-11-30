use std::num::ParseIntError;

use itertools::Itertools;

fn generator(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input.lines().map(|line| line.parse()).collect()
}

fn solve(packages: &[u64], size: u64) -> u64 {
    let sum = packages.iter().sum::<u64>() / size;
    let mut min = packages.len();

    for i in 1..packages.len() {
        if packages
            .iter()
            .combinations(i)
            .any(|combination| combination.iter().copied().sum::<u64>() == sum)
        {
            min = i;
            break;
        }
    }

    packages
        .iter()
        .combinations(min)
        .filter(|combination| combination.iter().copied().sum::<u64>() == sum)
        .map(|combination| combination.iter().copied().product())
        .min()
        .unwrap()
}

fn part1(input: &[u64]) -> u64 {
    solve(input, 3)
}

fn part2(input: &[u64]) -> u64 {
    solve(input, 4)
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

use anyhow::{Context, anyhow};
use itertools::Itertools;

fn generator(input: &str) -> anyhow::Result<Vec<i32>> {
    input
        .lines()
        .next()
        .context("unable to read input")?
        .split(',')
        .map(|value| value.parse().map_err(|_| anyhow!("unable to parse number")))
        .collect()
}

fn solve<F>(input: &[i32], cost: F) -> Option<i32>
where
    F: Fn(i32, i32) -> i32,
{
    let (&start, &end) = input.iter().minmax().into_option()?;
    (start..=end)
        .map(|destination| {
            input
                .iter()
                .map(|&position| cost(destination, position))
                .sum()
        })
        .min()
}

fn part1(input: &[i32]) -> Option<i32> {
    solve(input, |destination, position| {
        (position - destination).abs()
    })
}

fn part2(input: &[i32]) -> Option<i32> {
    solve(input, |destination, position| {
        let steps = (position - destination).abs();
        steps * (steps + 1) / 2
    })
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    let p2 = part2(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

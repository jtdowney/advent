use anyhow::Context;
use itertools::Itertools;

fn generator(input: &str) -> anyhow::Result<Vec<Vec<i32>>> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()
                .context("parsing numbers")
        })
        .collect()
}

fn expand(values: &[i32]) -> Option<(i32, i32)> {
    if values.iter().all(|&v| v == 0) {
        return Some((0, 0));
    }

    let next_level = values
        .iter()
        .tuple_windows()
        .map(|(a, b)| b - a)
        .collect_vec();
    let (next_forward, next_backward) = expand(&next_level)?;

    let forward = values.last()? + next_forward;
    let backward = values.first()? - next_backward;
    Some((forward, backward))
}

fn solve(input: &[Vec<i32>]) -> Option<(i32, i32)> {
    input.iter().try_fold((0, 0), |(p1, p2), values| {
        let (forward, backward) = expand(values)?;
        Some((p1 + forward, p2 + backward))
    })
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data).ok_or_else(|| anyhow::anyhow!("no solution"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

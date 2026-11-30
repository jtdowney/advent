use std::{collections::HashMap, iter};

use anyhow::{Context, Result};

fn solve(seen: &HashMap<usize, usize>) -> Result<(usize, usize)> {
    const PART1_TURN: usize = 2020;
    const PART2_TURN: usize = 30_000_000;

    let mut seen = seen.clone();
    let initial_len = seen.len();
    let target = PART2_TURN - initial_len;
    let p1_index = PART1_TURN - initial_len - 1;

    let mut round = initial_len;
    let mut p1 = None;
    let mut p2 = None;

    for (i, number) in iter::successors(Some(0), |number| {
        let next = match seen.get(number) {
            Some(last_seen) => round - last_seen,
            None => 0,
        };

        seen.insert(*number, round);
        round += 1;

        Some(next)
    })
    .take(target)
    .enumerate()
    {
        if i == p1_index {
            p1 = Some(number);
        }
        p2 = Some(number);
    }

    Ok((
        p1.context("Failed to calculate part 1")?,
        p2.context("Failed to calculate part 2")?,
    ))
}

fn generator(input: &str) -> Result<HashMap<usize, usize>> {
    input
        .split(',')
        .map(|s| {
            s.parse::<usize>()
                .with_context(|| format!("Failed to parse number: '{}'", s))
        })
        .enumerate()
        .map(|(i, r)| r.map(|s| (s, i)))
        .collect()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

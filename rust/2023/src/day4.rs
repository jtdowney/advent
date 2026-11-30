use std::collections::HashSet;

use anyhow::Context;

fn generator(input: &str) -> anyhow::Result<Vec<usize>> {
    input
        .lines()
        .map(|line| {
            let (_, numbers) = line.split_once(':').context("missing colon")?;
            let (left, right) = numbers.split_once('|').context("missing separator")?;
            let winning_numbers = left
                .split_ascii_whitespace()
                .map(str::parse)
                .collect::<Result<HashSet<usize>, _>>()?;
            let my_numbers = right
                .split_ascii_whitespace()
                .map(str::parse)
                .collect::<Result<HashSet<_>, _>>()?;

            let count = (&winning_numbers & &my_numbers).len();
            Ok(count)
        })
        .collect()
}

fn part1(input: &[usize]) -> usize {
    input
        .iter()
        .filter_map(|&count| {
            if count > 0 {
                Some(1 << (count - 1))
            } else {
                None
            }
        })
        .sum()
}

fn part2(input: &[usize]) -> usize {
    let mut copies = vec![1; input.len()];
    for (i, &count) in input.iter().enumerate() {
        for offset in 1..=count {
            copies[i + offset] += copies[i];
        }
    }

    copies.iter().sum()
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

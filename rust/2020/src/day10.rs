use std::collections::HashMap;

use anyhow::{Context, Result};

fn generator(input: &str) -> Result<Vec<usize>> {
    let mut numbers = input
        .lines()
        .map(|line| {
            line.parse::<usize>()
                .with_context(|| format!("Failed to parse number: '{}'", line))
        })
        .collect::<Result<Vec<_>>>()?;
    numbers.sort_unstable();
    Ok(numbers)
}

fn part1(input: &[usize]) -> usize {
    let (ones, threes) = input
        .iter()
        .scan(0, |prev, &value| {
            let diff = value - *prev;
            *prev = value;

            Some(diff)
        })
        .fold((0, 1), |(mut ones, mut threes), difference| {
            match difference {
                1 => ones += 1,
                3 => threes += 1,
                _ => {}
            }

            (ones, threes)
        });

    ones * threes
}

fn part2(input: &[usize]) -> Result<u64> {
    let goal = input.last().context("Input is empty")?;
    let mut cache = HashMap::new();

    for &i in input {
        cache.insert(i, 0);

        if i <= 3 {
            cache.entry(i).and_modify(|v| *v += 1);
        }

        let end = i.min(3);
        let total = (1..=end)
            .filter_map(|n| {
                let index = i - n;
                cache.get(&index)
            })
            .sum::<u64>();
        cache.entry(i).and_modify(|v| *v += total);
    }

    cache
        .get(goal)
        .copied()
        .context("Goal adapter not found in cache")
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

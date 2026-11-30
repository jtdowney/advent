use std::{collections::HashSet, num::ParseIntError};

fn generator(input: &str) -> Result<Vec<i32>, ParseIntError> {
    input.lines().map(|line| line.parse()).collect()
}

fn part1(input: &[i32]) -> i32 {
    input.iter().sum()
}

fn part2(input: &[i32]) -> i32 {
    input
        .iter()
        .cycle()
        .try_fold((0, HashSet::new()), |(previous, mut seen), value| {
            let current = previous + value;
            if seen.insert(current) {
                Ok((current, seen))
            } else {
                Err(current)
            }
        })
        .unwrap_err()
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

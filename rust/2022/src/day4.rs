use std::collections::HashSet;

use anyhow::Context;

type Assignments = HashSet<u32>;

fn parse_assignments(part: &str) -> Option<Assignments> {
    let mut range_parts = part.split('-');
    let start = range_parts.next().and_then(|n| n.parse().ok())?;
    let end = range_parts.next().and_then(|n| n.parse().ok())?;
    let set = (start..=end).collect();
    Some(set)
}

fn generator(input: &str) -> anyhow::Result<Vec<(Assignments, Assignments)>> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            let left = parts.next().and_then(parse_assignments)?;
            let right = parts.next().and_then(parse_assignments)?;
            Some((left, right))
        })
        .collect::<Option<Vec<_>>>()
        .context("unable to parse input")
}

fn part1(input: &[(Assignments, Assignments)]) -> usize {
    input
        .iter()
        .filter(|(left, right)| left.is_subset(right) || right.is_subset(left))
        .count()
}

fn part2(input: &[(Assignments, Assignments)]) -> usize {
    input
        .iter()
        .filter(|(left, right)| !left.is_disjoint(right))
        .count()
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

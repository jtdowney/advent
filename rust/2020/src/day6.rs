use std::collections::HashSet;

use itertools::Itertools;

fn generator(input: &str) -> Vec<Vec<HashSet<char>>> {
    input
        .split("\n\n")
        .map(|group| group.lines().map(|line| line.chars().collect()).collect())
        .collect()
}

fn part1(answers: &[Vec<HashSet<char>>]) -> usize {
    answers
        .iter()
        .map(|group| group.iter().flatten().unique().count())
        .sum()
}

fn part2(answers: &[Vec<HashSet<char>>]) -> usize {
    answers
        .iter()
        .map(|group| {
            ('a'..='z')
                .filter(|c| group.iter().all(|a| a.contains(c)))
                .count()
        })
        .sum()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

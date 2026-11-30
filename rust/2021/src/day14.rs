use std::{collections::HashMap, iter};

use anyhow::Context;
use itertools::Itertools;

type Pair = (char, char);

#[derive(Debug)]
struct Input {
    template: Vec<char>,
    rules: HashMap<Pair, char>,
}

fn generator(input: &str) -> anyhow::Result<Input> {
    let template = input
        .lines()
        .next()
        .map(|line| line.chars().collect())
        .context("unable to find template")?;

    let rules = input
        .lines()
        .skip(2)
        .map(|line| {
            let (from, to) = line.split_once(" -> ").context("unable to split rule")?;
            let from_parts = from.chars().collect::<Vec<char>>();
            let from = (from_parts[0], from_parts[1]);
            let to = to
                .chars()
                .next()
                .context("unable to find second rule part")?;
            Ok((from, to))
        })
        .collect::<anyhow::Result<_>>()?;

    Ok(Input { template, rules })
}

fn count_pairs(template: &[char]) -> HashMap<Pair, u64> {
    template.windows(2).fold(
        HashMap::with_capacity(template.len() * 2),
        |mut acc, parts| {
            let pair = (parts[0], parts[1]);
            *acc.entry(pair).or_default() += 1;
            acc
        },
    )
}

fn count_elements(polymer: &HashMap<Pair, u64>) -> HashMap<char, u64> {
    polymer.iter().fold(
        HashMap::with_capacity(polymer.len()),
        |mut acc, (&(left, _), &count)| {
            *acc.entry(left).or_default() += count;
            acc
        },
    )
}

fn expand(
    initial: HashMap<Pair, u64>,
    rules: &HashMap<Pair, char>,
) -> impl Iterator<Item = HashMap<Pair, u64>> + '_ {
    iter::successors(Some(initial), |initial| {
        let next = initial.iter().fold(
            HashMap::with_capacity(initial.len()),
            |mut acc, (&pair @ (left, right), count)| {
                if let Some(&middle) = rules.get(&pair) {
                    *acc.entry((left, middle)).or_default() += count;
                    *acc.entry((middle, right)).or_default() += count;
                }

                acc
            },
        );

        Some(next)
    })
    .skip(1)
}

fn polymer_score(polymer: &HashMap<Pair, u64>, last: char) -> anyhow::Result<u64> {
    let mut counts = count_elements(polymer);
    *counts.entry(last).or_default() += 1;

    let ((_, min), (_, max)) = counts
        .into_iter()
        .minmax_by_key(|&(_, count)| count)
        .into_option()
        .context("unable to find min/max")?;

    Ok(max - min)
}

fn solve(input: &Input) -> anyhow::Result<(u64, u64)> {
    let last = input
        .template
        .last()
        .copied()
        .context("unable to get last element")?;

    let initial = count_pairs(&input.template);
    let mut steps = expand(initial, &input.rules);
    let p1_polymer = steps.nth(9).context("unable to expand polymer")?;
    let p1 = polymer_score(&p1_polymer, last)?;

    let p2_polymer = steps.nth(29).context("unable to expand polymer")?;
    let p2 = polymer_score(&p2_polymer, last)?;

    Ok((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

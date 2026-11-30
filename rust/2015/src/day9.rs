use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
    sync::LazyLock,
};

use anyhow::Context;
use itertools::Itertools;
use regex::Regex;

static REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?P<start>.+) to (?P<end>.+) = (?P<distance>\d+)$").unwrap());

#[derive(Default)]
struct Input {
    locations: HashSet<String>,
    distances: HashMap<(String, String), usize>,
}

impl FromStr for Input {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        s.lines().try_fold(Input::default(), |mut acc, line| {
            let captures = REGEX.captures(line).context("unable to match line: {s}")?;
            let start = captures.name("start").unwrap().as_str().to_string();
            let end = captures.name("end").unwrap().as_str().to_string();
            let distance = captures
                .name("distance")
                .and_then(|v| v.as_str().parse().ok())
                .unwrap();
            acc.locations.insert(start.clone());
            acc.locations.insert(end.clone());
            acc.distances.insert((start, end), distance);
            Ok(acc)
        })
    }
}

fn generator(input: &str) -> anyhow::Result<Input> {
    input.parse()
}

fn distances(input: &Input) -> impl Iterator<Item = usize> + '_ {
    input
        .locations
        .iter()
        .permutations(input.locations.len())
        .filter_map(|route| {
            route
                .iter()
                .tuple_windows()
                .map(|(first, second)| {
                    input
                        .distances
                        .get(&(first.to_string(), second.to_string()))
                        .or_else(|| {
                            input
                                .distances
                                .get(&(second.to_string(), first.to_string()))
                        })
                })
                .sum()
        })
}

fn solve(input: &Input) -> (usize, usize) {
    distances(input).minmax().into_option().unwrap()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

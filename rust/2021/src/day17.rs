use std::{cmp::Ordering, iter};

use anyhow::Context;
use itertools::iproduct;
use regex::Regex;

type Pair = (i16, i16);

#[derive(Clone, Copy, Debug)]
struct Target {
    x1: i16,
    x2: i16,
    y1: i16,
    y2: i16,
}

impl Target {
    fn contains(&self, (x, y): Pair) -> bool {
        (self.x1..=self.x2).contains(&x) && (self.y1..=self.y2).contains(&y)
    }

    fn below(&self, (_, y): Pair) -> bool {
        y < self.y1
    }
}

struct Probe {
    position: Pair,
    velocity: Pair,
}

fn simulate(starting_velocity: Pair) -> impl Iterator<Item = Pair> {
    iter::successors(
        Some(Probe {
            position: (0, 0),
            velocity: starting_velocity,
        }),
        |probe| {
            let (x, y) = probe.position;
            let (vx, vy) = probe.velocity;

            let position = (x + vx, y + vy);
            let velocity = match vx.cmp(&0) {
                Ordering::Less => (vx + 1, vy - 1),
                Ordering::Equal => (0, vy - 1),
                Ordering::Greater => (vx - 1, vy - 1),
            };

            Some(Probe { position, velocity })
        },
    )
    .map(|probe| probe.position)
}

fn generator(input: &str) -> anyhow::Result<Target> {
    let re =
        Regex::new(r"target area: x=(?P<x1>\d+)..(?P<x2>\d+), y=(?P<y1>-?\d+)..(?P<y2>-?\d+)")?;
    let captures = re.captures(input).context("unable to match input")?;
    let x1 = captures["x1"].parse()?;
    let x2 = captures["x2"].parse()?;
    let y1 = captures["y1"].parse()?;
    let y2 = captures["y2"].parse()?;

    Ok(Target { x1, x2, y1, y2 })
}

fn solve(target: &Target) -> (Option<i16>, usize) {
    let mut max_y = None;
    let mut hits = 0;

    for starting_velocity in iproduct!(1..=target.x2, target.y1..=(1 - target.y1)) {
        if let Some(peak_y) = simulate(starting_velocity)
            .scan(i16::MIN, |prev_max_y, position @ (_, y)| {
                *prev_max_y = y.max(*prev_max_y);
                Some((*prev_max_y, position))
            })
            .take_while(|&(_, position)| !target.below(position))
            .find(|&(_, position)| target.contains(position))
            .map(|(peak_y, _)| peak_y)
        {
            max_y = Some(max_y.map_or(peak_y, |curr: i16| curr.max(peak_y)));
            hits += 1;
        }
    }

    (max_y, hits)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    let p1 = p1.ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

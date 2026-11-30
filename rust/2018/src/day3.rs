use std::collections::HashMap;

use anyhow::anyhow;
use itertools::iproduct;
use nom::{Finish, IResult, Parser};

#[derive(Clone, Copy, Debug)]
struct Claim {
    id: u16,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

fn claim(input: &str) -> IResult<&str, Claim> {
    use nom::{
        bytes::complete::tag,
        character::complete::{char, u16},
        combinator::map,
        sequence::{preceded, separated_pair},
    };

    map(
        (
            preceded(char('#'), u16),
            tag(" @ "),
            separated_pair(u16, char(','), u16),
            tag(": "),
            separated_pair(u16, char('x'), u16),
        ),
        |(id, _, (x, y), _, (width, height))| Claim {
            id,
            x,
            y,
            width,
            height,
        },
    )
    .parse(input)
}

fn generator(input: &str) -> anyhow::Result<Vec<Claim>> {
    input
        .lines()
        .map(|line| {
            claim(line)
                .finish()
                .map(|(_, claim)| claim)
                .map_err(|e| anyhow!("Failed to parse claim: {:?}", e))
        })
        .collect()
}

fn solve(input: &[Claim]) -> anyhow::Result<(usize, u16)> {
    let grid = input.iter().fold(HashMap::new(), |mut acc, claim| {
        for point in iproduct!(
            claim.x..claim.x + claim.width,
            claim.y..claim.y + claim.height
        ) {
            *acc.entry(point).or_insert(0usize) += 1;
        }

        acc
    });

    let p1 = grid.values().filter(|&&n| n > 1).count();
    let p2 = input
        .iter()
        .find(|claim| {
            iproduct!(
                claim.x..claim.x + claim.width,
                claim.y..claim.y + claim.height
            )
            .all(|point| grid[&point] == 1)
        })
        .map(|claim| claim.id)
        .ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;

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

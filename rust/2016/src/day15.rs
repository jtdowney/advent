use anyhow::Context;
use regex::Regex;

#[derive(Clone, Copy)]
struct Disc {
    positions: usize,
    start: usize,
}

fn generator(input: &str) -> anyhow::Result<Vec<Disc>> {
    let regex = Regex::new(r"Disc #\d+ has (\d+) positions; at time=0, it is at position (\d+).")?;
    input
        .lines()
        .map(|line| {
            let captures = regex.captures(line).context("unable to match line")?;
            let positions = captures[1].parse()?;
            let start = captures[2].parse()?;
            Ok(Disc { positions, start })
        })
        .collect()
}

fn aligned(discs: &[Disc], time: usize) -> bool {
    discs
        .iter()
        .enumerate()
        .all(|(i, disc)| (disc.start + time + i + 1).is_multiple_of(disc.positions))
}

fn solve(input: &[Disc]) -> anyhow::Result<(usize, usize)> {
    let p1 = (0..)
        .find(|&time| aligned(input, time))
        .ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;

    let mut discs = input.to_vec();
    discs.push(Disc {
        positions: 11,
        start: 0,
    });

    let p2 = (p1..)
        .find(|&time| aligned(&discs, time))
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

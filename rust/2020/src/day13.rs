use anyhow::{Context, Result};
use num::Integer;

struct State {
    start_time: i64,
    busses: Vec<(i64, i64)>,
}

fn generator(input: &str) -> Result<State> {
    let mut lines = input.lines();
    let start_time = lines
        .next()
        .context("Missing start time")?
        .parse()
        .context("Failed to parse start time")?;
    let busses = lines
        .next()
        .context("Missing bus schedule")?
        .split(',')
        .enumerate()
        .filter_map(|(i, n)| n.parse().ok().map(|n| (i as i64, n)))
        .collect::<Vec<(i64, i64)>>();

    Ok(State { start_time, busses })
}

fn part1(state: &State) -> i64 {
    let (bus, end_time) = (state.start_time..)
        .find_map(|t| {
            state
                .busses
                .iter()
                .copied()
                .find(|&(_, b)| t.gcd(&b) != 1)
                .map(|(_, b)| (b, t))
        })
        .expect("No valid bus found");

    (end_time - state.start_time) * bus
}

fn part2(state: &State) -> i64 {
    let product: i64 = state.busses.iter().map(|(_, b)| b).product();
    state
        .busses
        .iter()
        .map(|(i, b)| (b - i, b))
        .map(|(residue, modulus)| {
            let p = product / modulus;
            let g = p.extended_gcd(modulus);
            residue * (g.x % modulus + modulus) * p
        })
        .sum::<i64>()
        % product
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

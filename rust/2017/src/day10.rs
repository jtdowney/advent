use std::num::ParseIntError;

use advent_2017::knot_hasher::KnotHasher;

fn part1(input: &str) -> Result<u32, ParseIntError> {
    let data = input
        .split(',')
        .map(|part| part.parse())
        .collect::<Result<Vec<u8>, _>>()?;
    let mut hasher = KnotHasher::default();
    hasher.mix_all(&data);

    let product = hasher.state.iter().take(2).map(|&n| u32::from(n)).product();
    Ok(product)
}

fn part2(input: &[u8]) -> String {
    let mut hasher = KnotHasher::default();
    hasher.hash(input).to_string()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let p1 = part1(&input)?;
    let p2 = part2(input.as_bytes());
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

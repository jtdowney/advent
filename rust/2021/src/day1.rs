use std::num::ParseIntError;

fn generator(input: &str) -> Result<Vec<u32>, ParseIntError> {
    input.lines().map(str::parse).collect()
}

fn part1(input: &[u32]) -> usize {
    input
        .windows(2)
        .filter(|readings| readings[1] > readings[0])
        .count()
}

fn part2(input: &[u32]) -> usize {
    let sums: Vec<u32> = input
        .windows(3)
        .map(|readings| readings.iter().sum())
        .collect();
    sums.windows(2).filter(|parts| parts[1] > parts[0]).count()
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

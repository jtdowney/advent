fn generator(input: &str) -> Option<Vec<u32>> {
    input.chars().map(|c| c.to_digit(10)).collect()
}

fn part1(input: &[u32]) -> u32 {
    input
        .iter()
        .enumerate()
        .filter(|&(i, n)| *n == input[(i + 1) % input.len()])
        .map(|(_, n)| n)
        .sum()
}

fn part2(input: &[u32]) -> u32 {
    let half = input.len() / 2;
    input
        .iter()
        .enumerate()
        .filter(|&(i, n)| *n == input[(i + half) % input.len()])
        .map(|(_, n)| n)
        .sum()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input).ok_or_else(|| anyhow::anyhow!("parsing input"))?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

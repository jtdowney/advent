use std::collections::HashSet;

fn solve(input: &[u8], length: usize) -> Option<usize> {
    input
        .windows(length)
        .position(|window| {
            let set = window.iter().collect::<HashSet<_>>();
            set.len() == length
        })
        .map(|i| i + length)
}

fn part1(input: &[u8]) -> Option<usize> {
    solve(input, 4)
}

fn part2(input: &[u8]) -> Option<usize> {
    solve(input, 14)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let p1 = part1(input.as_bytes()).ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    let p2 = part2(input.as_bytes()).ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

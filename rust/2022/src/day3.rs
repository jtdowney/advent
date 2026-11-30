use std::collections::HashSet;

fn priority(c: char) -> u32 {
    if c.is_uppercase() {
        u32::from(c) - 64 + 26
    } else {
        u32::from(c) - 96
    }
}

fn generator(input: &str) -> Vec<String> {
    input.lines().map(str::to_string).collect()
}

fn part1(input: &[String]) -> u32 {
    input
        .iter()
        .map(|sack| {
            let chars = sack.chars().collect::<Vec<_>>();
            let (left, right) = chars.split_at(sack.len() / 2);

            let left = left.iter().collect::<HashSet<_>>();
            let right = right.iter().collect::<HashSet<_>>();
            left.intersection(&right)
                .map(|&c| priority(*c))
                .sum::<u32>()
        })
        .sum()
}

fn part2(input: &[String]) -> u32 {
    input
        .chunks(3)
        .map(|sacks| {
            let badges = sacks
                .iter()
                .map(|sack| sack.chars().collect::<HashSet<_>>())
                .reduce(|acc, item| &acc & &item);

            badges
                .iter()
                .map(|chars| chars.iter().map(|&c| priority(c)).sum::<u32>())
                .sum::<u32>()
        })
        .sum()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

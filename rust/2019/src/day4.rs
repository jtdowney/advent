use anyhow::Context;

fn generator(input: &str) -> anyhow::Result<(u32, u32)> {
    let numbers = input
        .split('-')
        .map(|s| s.parse::<u32>().context("parse number"))
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok((numbers[0], numbers[1]))
}

fn is_sorted(code: &str) -> bool {
    let mut sorted = code.as_bytes().to_vec();
    sorted.sort();
    sorted == code.as_bytes()
}

fn part1(&(min, max): &(u32, u32)) -> usize {
    (min..=max)
        .map(|code| code.to_string())
        .filter(|code| code.as_bytes().windows(2).any(|part| part[0] == part[1]))
        .filter(|code| is_sorted(code))
        .count()
}

fn part2(&(min, max): &(u32, u32)) -> usize {
    (min..=max)
        .map(|code| code.to_string())
        .filter(|code| {
            code.as_bytes()
                .windows(2)
                .any(|part| part[0] == part[1] && code.matches(part[0] as char).count() == 2)
        })
        .filter(|code| is_sorted(code))
        .count()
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

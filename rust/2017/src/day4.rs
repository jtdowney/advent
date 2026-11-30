use itertools::Itertools;

fn generator(input: &str) -> Vec<Vec<String>> {
    input
        .lines()
        .map(|line| line.split_whitespace().map(|s| s.to_string()).collect())
        .collect()
}

fn part1(input: &[Vec<String>]) -> usize {
    input
        .iter()
        .filter(|line| line.iter().combinations(2).all(|pair| pair[0] != pair[1]))
        .count()
}

fn part2(input: &[Vec<String>]) -> usize {
    input
        .iter()
        .filter(|line| {
            line.iter()
                .combinations(2)
                .all(|pair| pair[0].chars().sorted().ne(pair[1].chars().sorted()))
        })
        .count()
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

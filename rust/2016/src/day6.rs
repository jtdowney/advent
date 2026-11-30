use itertools::Itertools;

fn generator(input: &str) -> Vec<Vec<char>> {
    let mut columns = vec![vec![]; input.lines().next().unwrap().len()];

    for line in input.lines() {
        for (i, c) in line.chars().enumerate() {
            columns[i].push(c);
        }
    }

    columns
}

fn part1(input: &[Vec<char>]) -> String {
    input
        .iter()
        .filter_map(|column| {
            column
                .iter()
                .counts()
                .into_iter()
                .max_by_key(|&(_, count)| count)
                .map(|(c, _)| c)
        })
        .collect()
}

fn part2(input: &[Vec<char>]) -> String {
    input
        .iter()
        .filter_map(|column| {
            column
                .iter()
                .counts()
                .into_iter()
                .min_by_key(|&(_, count)| count)
                .map(|(c, _)| c)
        })
        .collect()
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

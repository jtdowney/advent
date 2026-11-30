use anyhow::Context;

fn generator(input: &str) -> anyhow::Result<Vec<Vec<usize>>> {
    input.lines().try_fold(vec![vec![]], |mut acc, line| {
        if line.is_empty() {
            acc.push(vec![]);
            return Ok(acc);
        }

        let current = acc.last_mut().context("unable to get last element")?;
        let value = line.parse()?;
        current.push(value);

        Ok(acc)
    })
}

fn part1(input: &[Vec<usize>]) -> Option<usize> {
    input
        .iter()
        .map(|values| values.iter().sum::<usize>())
        .max()
}

fn part2(input: &[Vec<usize>]) -> usize {
    let mut totals = input
        .iter()
        .map(|values| values.iter().sum::<usize>())
        .collect::<Vec<usize>>();
    totals.sort_unstable();
    totals.iter().rev().take(3).sum()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

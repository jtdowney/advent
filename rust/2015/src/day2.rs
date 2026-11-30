use anyhow::Context;

type Dimension = (usize, usize, usize);

fn generator(input: &str) -> anyhow::Result<Vec<Dimension>> {
    let dimensions = input
        .lines()
        .map(|line| {
            let mut gift = line.trim().split('x').map(|d| d.parse().ok());
            Ok((
                gift.next().flatten().context("unable to read length")?,
                gift.next().flatten().context("unable to read width")?,
                gift.next().flatten().context("unable to read height")?,
            ))
        })
        .collect::<anyhow::Result<Vec<Dimension>>>()?;

    Ok(dimensions)
}

fn part1(dimensions: &[Dimension]) -> usize {
    dimensions
        .iter()
        .map(|&(l, w, h)| {
            let sides = [l * w, w * h, h * l];
            let smallest = sides.iter().copied().min().unwrap();
            sides.iter().map(|&n| n * 2).sum::<usize>() + smallest
        })
        .sum()
}

fn part2(dimensions: &[Dimension]) -> usize {
    dimensions
        .iter()
        .map(|&(l, w, h)| {
            let mut sides = [l, w, h];
            sides.sort_unstable();

            sides.iter().copied().take(2).map(|n| n * 2).sum::<usize>()
                + sides.iter().product::<usize>()
        })
        .sum()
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

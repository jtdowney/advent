use anyhow::Context;

#[derive(Clone, Copy)]
struct Race {
    time: u16,
    distance: u16,
}

fn generator(input: &str) -> anyhow::Result<Vec<Race>> {
    let (times, distances) = input.split_once('\n').context("no newline")?;
    let (_, times) = times.split_once(':').context("no colon")?;
    let (_, distances) = distances.split_once(':').context("no colon")?;

    times
        .split_ascii_whitespace()
        .map(str::parse)
        .zip(distances.split_whitespace().map(str::parse))
        .map(|(time, distance)| {
            Ok(Race {
                time: time?,
                distance: distance?,
            })
        })
        .collect()
}

fn part1(input: &[Race]) -> usize {
    input
        .iter()
        .map(|&Race { time, distance }| {
            (1..time)
                .filter(|speed| {
                    let remaining = time - speed;
                    remaining * speed > distance
                })
                .count()
        })
        .product()
}

fn part2(input: &[Race]) -> anyhow::Result<usize> {
    let time = input
        .iter()
        .map(|&Race { time, .. }| time.to_string())
        .collect::<String>()
        .parse::<u64>()?;
    let distance = input
        .iter()
        .map(|&Race { distance, .. }| distance.to_string())
        .collect::<String>()
        .parse::<u64>()?;

    let count = (1..time)
        .filter(|speed| {
            let remaining = time - speed;
            remaining * speed > distance
        })
        .count();
    Ok(count)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

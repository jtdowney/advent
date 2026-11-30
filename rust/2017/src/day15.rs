use anyhow::Context;

const REDUCER: u64 = 2_147_483_647;

#[derive(Clone, Copy)]
struct Generator {
    previous: u64,
    factor: u64,
}

impl Iterator for Generator {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let value = (self.previous * self.factor) % REDUCER;
        self.previous = value;
        Some(value)
    }
}

fn generator(input: &str) -> anyhow::Result<(Generator, Generator)> {
    let mut lines = input.lines();
    let seed_a = lines
        .next()
        .and_then(|line| line.split(' ').next_back())
        .context("unable to get value")?
        .parse::<u64>()?;
    let seed_b = lines
        .next()
        .and_then(|line| line.split(' ').next_back())
        .context("unable to get value")?
        .parse::<u64>()?;

    Ok((
        Generator {
            previous: seed_a,
            factor: 16807,
        },
        Generator {
            previous: seed_b,
            factor: 48271,
        },
    ))
}

fn part1(input: &(Generator, Generator)) -> usize {
    let (a, b) = *input;
    a.zip(b)
        .take(40_000_000)
        .filter(|&(a, b)| a & 0xFFFF == b & 0xFFFF)
        .count()
}

fn part2(input: &(Generator, Generator)) -> usize {
    let (a, b) = *input;
    a.filter(|a| a % 4 == 0)
        .zip(b.filter(|b| b % 8 == 0))
        .take(5_000_000)
        .filter(|&(a, b)| a & 0xFFFF == b & 0xFFFF)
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

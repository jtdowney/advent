use std::iter;

use anyhow::Context;

struct Password<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

impl<'a> TryFrom<&'a str> for Password<'a> {
    type Error = anyhow::Error;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        let mut lines = value.lines();
        let seed = lines
            .next()
            .and_then(|line| line.strip_prefix("Seed: "))
            .context("no seed")?;
        let start = lines
            .next()
            .and_then(|line| line.strip_prefix("Password start: "))
            .context("no start")
            .and_then(|value| value.parse().context("start not a number"))?;
        let length = lines
            .next()
            .and_then(|line| line.strip_prefix("Password length: "))
            .context("no length")
            .and_then(|value| value.parse().context("length not a number"))?;

        Ok(Self {
            seed,
            start,
            length,
        })
    }
}

fn generator(input: &str) -> anyhow::Result<Password<'_>> {
    input.try_into()
}

fn char_at(seed: &str, index: usize) -> Option<char> {
    let index = iter::successors(Some(index), |&index| {
        if index < seed.len() {
            return None;
        }

        let rest_start = index - seed.len();
        let step = (8 * rest_start + 1).isqrt().div_ceil(2);
        let offset = rest_start - step * (step - 1) / 2;
        Some(2 * step - 2 - offset)
    })
    .last()?;

    seed.chars().nth(index)
}

fn part1(input: &Password) -> Option<String> {
    let start = input.start.checked_sub(1)?;
    let end = start.checked_add(input.length)?;
    let seed = input.seed.chars().collect::<Vec<_>>();

    (1..)
        .scan(seed, |password, n| {
            let range = n - 1..2 * n - 1;
            if range.end > password.len() {
                return None;
            }
            let prev_len = password.len();
            password.extend_from_within(range);
            password[prev_len..].reverse();
            Some(password.get(start..end).map(|s| s.iter().collect()))
        })
        .flatten()
        .next()
}

fn part2(input: &Password) -> Option<String> {
    let start = input.start + 100_000_000_000_000 - 1;
    (start..start + input.length)
        .map(|i| char_at(input.seed, i))
        .collect()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data).context("failed to compute part 1")?;
    let p2 = part2(&data).context("failed to compute part 2")?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(&generator(SAMPLE).unwrap()),
            Some("dceacbed".to_string())
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(&generator(SAMPLE).unwrap()),
            Some("edebcaac".to_string())
        );
    }
}

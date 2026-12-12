use std::str::FromStr;

use anyhow::anyhow;
use itertools::Itertools;
use winnow::{
    ascii::dec_int,
    combinator::{alt, opt, preceded, seq, terminated},
    prelude::*,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Add(i64),
    SubFrom(i64),
}

impl Operation {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Self::Add(value) => acc + value,
            Self::SubFrom(value) => value - acc,
        }
    }

    fn invert(self, (lo, hi): (i64, i64)) -> (i64, i64) {
        match self {
            Self::Add(value) => (lo - value, hi - value),
            Self::SubFrom(value) => (value - hi, value - lo),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn matches(self, acc: i64) -> bool {
        match self {
            Self::LessThan(value) => acc < value,
            Self::GreaterThan(value) => acc > value,
        }
    }

    fn clamp_true(self, (lo, hi): (i64, i64)) -> Option<(i64, i64)> {
        let (lo, hi) = match self {
            Self::LessThan(value) => (lo, hi.min(value - 1)),
            Self::GreaterThan(value) => (lo.max(value + 1), hi),
        };

        (lo <= hi).then_some((lo, hi))
    }

    fn clamp_false(self, (lo, hi): (i64, i64)) -> Option<(i64, i64)> {
        let (lo, hi) = match self {
            Self::LessThan(value) => (lo.max(value), hi),
            Self::GreaterThan(value) => (lo, hi.min(value)),
        };

        (lo <= hi).then_some((lo, hi))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    op: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn invert(&self, range: (i64, i64)) -> [Option<(i64, i64)>; 2] {
        let inverted = self.op.invert(range);
        match self.condition {
            None => [Some(inverted), None],
            Some(cond) => [cond.clamp_true(inverted), cond.clamp_false(range)],
        }
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn operation(input: &mut &str) -> winnow::Result<Operation> {
            alt((
                preceded("acc + ", dec_int::<_, i64, _>).map(Operation::Add),
                terminated(dec_int::<_, i64, _>, " - acc").map(Operation::SubFrom),
            ))
            .parse_next(input)
        }

        fn condition(input: &mut &str) -> winnow::Result<Condition> {
            alt((
                preceded(" if acc < ", dec_int::<_, i64, _>).map(Condition::LessThan),
                preceded(" if acc > ", dec_int::<_, i64, _>).map(Condition::GreaterThan),
            ))
            .parse_next(input)
        }

        fn instruction(input: &mut &str) -> winnow::Result<Instruction> {
            seq!(Instruction {
                _: "acc = ",
                op: operation,
                condition: opt(condition),
            })
            .parse_next(input)
        }

        instruction.parse(s).map_err(|e| anyhow!("{e}"))
    }
}

fn generator(input: &str) -> anyhow::Result<Vec<Instruction>> {
    input.lines().map(str::parse).collect()
}

fn part1(input: &[Instruction]) -> i64 {
    input.iter().fold(2026, |acc, inst| {
        if inst.condition.is_none_or(|c| c.matches(acc)) {
            inst.op.apply(acc)
        } else {
            acc
        }
    })
}

fn part2(input: &[Instruction]) -> i64 {
    input
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |intervals, inst| {
            intervals
                .into_iter()
                .flat_map(|range| inst.invert(range).into_iter().flatten())
                .sorted_unstable()
                .coalesce(|(a_lo, a_hi), (b_lo, b_hi)| {
                    if b_lo <= a_hi.saturating_add(1) {
                        Ok((a_lo, a_hi.max(b_hi)))
                    } else {
                        Err(((a_lo, a_hi), (b_lo, b_hi)))
                    }
                })
                .collect()
        })
        .into_iter()
        .map(|(lo, hi)| hi - lo + 1)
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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(SAMPLE).unwrap()), 3545);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(SAMPLE).unwrap()), 40);
    }
}

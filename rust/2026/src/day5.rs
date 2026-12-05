use std::iter::repeat_n;

use anyhow::anyhow;
use itertools::Itertools;
use winnow::{
    ascii::digit1,
    combinator::{alt, delimited, preceded, separated_pair},
    error::ContextError,
    prelude::*,
};

const MAX_VALUE: i64 = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button<'a> {
    Append(&'a str),
    Multiply(i64),
    Divide(i64),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> TryFrom<&'a str> for Button<'a> {
    type Error = anyhow::Error;

    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        delimited(
            '[',
            alt::<_, _, ContextError, _>((
                "oct".value(Button::Octal),
                "bksp".value(Button::Backspace),
                preceded('*', digit1.parse_to()).map(Button::Multiply),
                preceded('/', digit1.parse_to()).map(Button::Divide),
                separated_pair(digit1, "->", digit1).map(|(a, b)| Button::Replace(a, b)),
                digit1.map(Button::Append),
            )),
            ']',
        )
        .parse(s)
        .map_err(|e| anyhow!("{e}"))
    }
}

impl Button<'_> {
    fn apply(&self, input: i64) -> i64 {
        let result = match self {
            Button::Append(s) => format!("{input}{s}").parse().ok(),
            Button::Multiply(n) => input.checked_mul(*n),
            Button::Divide(n) => Some(input.checked_div(*n).unwrap_or_default()),
            Button::Replace(a, b) => input.to_string().replace(a, b).parse().ok(),
            Button::Octal => format!("{input:o}").parse().ok(),
            Button::Backspace => Some(input / 10),
        };

        result.filter(|&v| v <= MAX_VALUE).unwrap_or(input)
    }
}

fn generator(input: &str) -> anyhow::Result<Vec<Button<'_>>> {
    input
        .split_ascii_whitespace()
        .map(Button::try_from)
        .collect()
}

fn part1(input: &[Button<'_>]) -> i64 {
    (1..=3)
        .flat_map(|size| repeat_n(input, size).multi_cartesian_product())
        .map(|seq| seq.iter().fold(0, |acc, button| button.apply(acc)))
        .unique()
        .sum()
}

fn part2(input: &[Button<'_>]) -> i64 {
    let mut seen = [false; (MAX_VALUE + 1) as usize];
    seen[0] = true;

    let mut sum = 0;
    let mut stack = vec![0];
    while let Some(value) = stack.pop() {
        for button in input {
            let next = button.apply(value);
            let idx = next as usize;
            if !seen[idx] {
                seen[idx] = true;
                sum += next;
                stack.push(next);
            }
        }
    }

    sum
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

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_parse_button() {
        assert_eq!(Button::try_from("[3]").unwrap(), Button::Append("3"));
        assert_eq!(Button::try_from("[*11]").unwrap(), Button::Multiply(11));
        assert_eq!(Button::try_from("[/7]").unwrap(), Button::Divide(7));
        assert_eq!(
            Button::try_from("[1->8]").unwrap(),
            Button::Replace("1", "8")
        );
        assert_eq!(Button::try_from("[oct]").unwrap(), Button::Octal);
        assert_eq!(Button::try_from("[bksp]").unwrap(), Button::Backspace);
        assert!(Button::try_from("[]").is_err());
        assert!(Button::try_from("[1->]").is_err());
        assert!(Button::try_from("[octa]").is_err());
        assert!(Button::try_from("[3]extra").is_err());
    }

    #[test]
    fn test_button_apply() {
        assert_eq!(Button::Append("9").apply(0), 9);
        assert_eq!(Button::Append("9").apply(12), 129);
        assert_eq!(Button::Append("9").apply(1234), 1234);
        assert_eq!(Button::Multiply(9).apply(9), 81);
        assert_eq!(Button::Multiply(11).apply(0), 0);
        assert_eq!(Button::Multiply(2).apply(4096), 8192);
        assert_eq!(Button::Multiply(2).apply(8192), 8192);
        assert_eq!(Button::Divide(2).apply(9), 4);
        assert_eq!(Button::Divide(2).apply(8), 4);
        assert_eq!(Button::Replace("1", "9").apply(81), 89);
        assert_eq!(Button::Replace("1", "0").apply(10), 0);
        assert_eq!(Button::Octal.apply(89), 131);
        assert_eq!(Button::Octal.apply(4096), 4096);
        assert_eq!(Button::Backspace.apply(131), 13);
        assert_eq!(Button::Backspace.apply(9), 0);
        assert_eq!(Button::Backspace.apply(0), 0);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(SAMPLE).unwrap()), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(SAMPLE).unwrap()), 35332647);
    }
}

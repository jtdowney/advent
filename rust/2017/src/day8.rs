use std::collections::HashMap;

use anyhow::anyhow;
use nom::{Finish, IResult, Parser};

#[derive(Debug, Clone, Copy)]
enum Operation {
    Increment(i32),
    Decrement(i32),
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    GreaterThan(i32),
    LessThan(i32),
    GreaterThanOrEqual(i32),
    LessThanOrEqual(i32),
    Equal(i32),
    NotEqual(i32),
}

#[derive(Debug, Clone)]
struct Instruction {
    operation_register: String,
    operation: Operation,
    condition_register: String,
    condition: Condition,
}

fn register(input: &str) -> IResult<&str, String> {
    use nom::{character::complete::alpha1, combinator::map};
    map(alpha1, String::from).parse(input)
}

fn instruction(input: &str) -> IResult<&str, Instruction> {
    use nom::{
        branch::alt,
        bytes::complete::tag,
        character::complete::{i32, space1},
        combinator::map,
        sequence::preceded,
    };

    let operation = alt((
        map(preceded(tag("inc "), i32), Operation::Increment),
        map(preceded(tag("dec "), i32), Operation::Decrement),
    ));
    let condition = alt((
        map(preceded(tag("> "), i32), Condition::GreaterThan),
        map(preceded(tag("< "), i32), Condition::LessThan),
        map(preceded(tag(">= "), i32), Condition::GreaterThanOrEqual),
        map(preceded(tag("<= "), i32), Condition::LessThanOrEqual),
        map(preceded(tag("== "), i32), Condition::Equal),
        map(preceded(tag("!= "), i32), Condition::NotEqual),
    ));

    map(
        (
            register,
            space1,
            operation,
            space1,
            tag("if "),
            register,
            space1,
            condition,
        ),
        |(operation_register, _, operation, _, _, condition_register, _, condition)| Instruction {
            operation_register,
            operation,
            condition_register,
            condition,
        },
    )
    .parse(input)
}

fn generator(input: &str) -> anyhow::Result<Vec<Instruction>> {
    input
        .lines()
        .map(|line| {
            instruction(line)
                .finish()
                .map(|(_, i)| i)
                .map_err(|e| anyhow!("Invalid instruction {:?}: {}", line, e))
        })
        .collect()
}

fn solve(input: &[Instruction]) -> (i32, i32) {
    let mut state: HashMap<String, i32> = HashMap::new();
    let mut peak = 0;

    for instruction in input {
        let condition_register = state
            .entry(instruction.condition_register.clone())
            .or_default();
        let condition = match instruction.condition {
            Condition::GreaterThan(v) => *condition_register > v,
            Condition::LessThan(v) => *condition_register < v,
            Condition::GreaterThanOrEqual(v) => *condition_register >= v,
            Condition::LessThanOrEqual(v) => *condition_register <= v,
            Condition::Equal(v) => *condition_register == v,
            Condition::NotEqual(v) => *condition_register != v,
        };

        let operation_register = state
            .entry(instruction.operation_register.clone())
            .or_default();
        if condition {
            match instruction.operation {
                Operation::Increment(v) => *operation_register += v,
                Operation::Decrement(v) => *operation_register -= v,
            }

            peak = peak.max(*operation_register);
        }
    }

    let final_max = state.into_values().max().unwrap_or_default();
    (final_max, peak)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

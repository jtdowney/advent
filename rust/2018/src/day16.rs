use std::{
    collections::{HashMap, HashSet},
    num::ParseIntError,
};

use anyhow::Context;
use regex::Regex;

use advent_2018::vm::{ALL_OPCODES, Instruction, Opcode};

type Registers = Vec<usize>;

#[derive(Debug)]
struct Example {
    before: Registers,
    after: Registers,
    instruction: (u8, usize, usize, usize),
}

struct Input {
    examples: Vec<Example>,
    program: Vec<Vec<u8>>,
}

fn generator(input: &str) -> anyhow::Result<Input> {
    let parts = input
        .split("\n\n\n")
        .map(|part| part.into())
        .collect::<Vec<String>>();
    let input = parts[0]
        .lines()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect::<Vec<String>>();

    let re = Regex::new(r"(\d)").unwrap();

    let examples = input
        .chunks(3)
        .map(|lines| {
            let before = re
                .captures_iter(&lines[0])
                .map(|c| c[1].parse().unwrap())
                .collect();

            let mut instruction_parts = lines[1].split_whitespace();
            let instruction1 = instruction_parts
                .next()
                .and_then(|s| s.parse().ok())
                .context("unable to parse instruction")?;
            let instruction2 = instruction_parts
                .next()
                .and_then(|s| s.parse().ok())
                .context("unable to parse instruction")?;
            let instruction3 = instruction_parts
                .next()
                .and_then(|s| s.parse().ok())
                .context("unable to parse instruction")?;
            let instruction4 = instruction_parts
                .next()
                .and_then(|s| s.parse().ok())
                .context("unable to parse instruction")?;
            let instruction = (instruction1, instruction2, instruction3, instruction4);

            let after = re
                .captures_iter(&lines[2])
                .map(|c| c[1].parse())
                .collect::<Result<_, ParseIntError>>()?;

            Ok(Example {
                before,
                after,
                instruction,
            })
        })
        .collect::<anyhow::Result<Vec<Example>>>()?;

    let program = parts[1]
        .lines()
        .filter(|s| !s.is_empty())
        .map(|line| {
            line.split_whitespace()
                .map(|item| item.parse().unwrap())
                .collect()
        })
        .collect::<Vec<Vec<u8>>>();

    Ok(Input { examples, program })
}

fn solve(input: &Input) -> (usize, usize) {
    let mut p1 = 0;
    let mut candidates = HashMap::new();

    for Example {
        before,
        after,
        instruction: (code, a, b, c),
    } in &input.examples
    {
        let matching = ALL_OPCODES
            .iter()
            .copied()
            .filter(|&opcode| Instruction(opcode, *a, *b, *c).apply_to(before) == *after)
            .collect::<HashSet<Opcode>>();

        if matching.len() >= 3 {
            p1 += 1;
        }

        candidates.insert(*code, matching);
    }

    let mut opcode_mapping = HashMap::new();
    loop {
        for code in opcode_mapping.keys() {
            candidates.remove(code);
        }

        if candidates.is_empty() {
            break;
        }

        let used_opcodes = opcode_mapping
            .values()
            .copied()
            .collect::<HashSet<Opcode>>();
        let filtered_candidates = candidates
            .iter()
            .map(|(code, opcodes)| {
                (
                    code,
                    opcodes
                        .iter()
                        .filter(|opcode| !used_opcodes.contains(opcode))
                        .copied()
                        .collect::<Vec<Opcode>>(),
                )
            })
            .filter(|(_, opcodes)| opcodes.len() == 1)
            .map(|(code, opcodes)| (*code, opcodes[0]))
            .collect::<HashMap<u8, Opcode>>();

        opcode_mapping.extend(filtered_candidates);
    }

    let instructions = input.program.iter().map(|args| {
        Instruction(
            opcode_mapping[&args[0]],
            args[1] as usize,
            args[2] as usize,
            args[3] as usize,
        )
    });

    let mut registers = vec![0, 0, 0, 0];
    for instruction in instructions {
        registers = instruction.apply_to(&registers);
    }

    (p1, registers[0])
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

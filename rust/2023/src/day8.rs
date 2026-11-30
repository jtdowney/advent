use std::collections::HashMap;

use anyhow::Context;
use num::Integer;

const START: &str = "AAA";
const END: &str = "ZZZ";

type Map = HashMap<String, (String, String)>;

fn generator(input: &str) -> anyhow::Result<(String, Map)> {
    let (instructions, rest) = input.split_once("\n\n").context("splitting instructions")?;
    let instructions = instructions.to_owned();

    let map = rest
        .lines()
        .map(|line| {
            let (node, next_steps) = line.split_once(" = ").context("splitting equals")?;
            let (left, right) = next_steps.split_once(", ").context("splitting comma")?;

            let node = node.to_owned();
            let left = left.trim_start_matches('(').to_owned();
            let right = right.trim_end_matches(')').to_owned();
            Ok((node, (left, right)))
        })
        .collect::<anyhow::Result<Map>>()?;

    Ok((instructions, map))
}

fn part1(input: &(String, Map)) -> usize {
    let (instructions, map) = input;
    instructions
        .chars()
        .cycle()
        .scan(START, |state, instruction| {
            if *state == END {
                return None;
            }

            map.get(*state).map(|(left, right)| {
                if instruction == 'L' {
                    *state = left.as_str();
                } else {
                    *state = right.as_str();
                }

                instruction
            })
        })
        .count()
}

fn part2(input: &(String, Map)) -> Option<usize> {
    let (instructions, map) = input;
    let start_nodes = map
        .keys()
        .filter(|key| key.ends_with('A'))
        .cloned()
        .collect::<Vec<String>>();

    start_nodes
        .iter()
        .map(|start| {
            instructions
                .chars()
                .cycle()
                .scan(start.as_str(), |state, instruction| {
                    if state.ends_with('Z') {
                        return None;
                    }

                    map.get(*state).map(|(left, right)| {
                        if instruction == 'L' {
                            *state = left.as_str();
                        } else {
                            *state = right.as_str();
                        }

                        instruction
                    })
                })
                .count()
        })
        .reduce(|acc, length| acc.lcm(&length))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

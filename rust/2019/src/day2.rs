use itertools::iproduct;

use advent_2019::intcode::{ComputerState, parse_program, run_to_completion};

const SEARCH: i64 = 19690720;

fn generate(input: &str) -> anyhow::Result<Vec<i64>> {
    parse_program(input)
}

fn execute_intcode(noun: i64, verb: i64, program: &[i64]) -> i64 {
    let mut state = ComputerState::new(program);
    state.memory[1] = noun;
    state.memory[2] = verb;

    let (final_state, _) = run_to_completion(state);
    final_state.memory[0]
}

fn part1(program: &[i64]) -> i64 {
    execute_intcode(12, 2, program)
}

fn part2(program: &[i64]) -> Option<i64> {
    iproduct!(0..=99, 0..=99)
        .find(|&(noun, verb)| execute_intcode(noun, verb, program) == SEARCH)
        .map(|(noun, verb)| 100 * noun + verb)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generate(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

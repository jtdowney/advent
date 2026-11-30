use advent_2019::intcode::{parse_program, run_with_inputs};

fn generate(input: &str) -> anyhow::Result<Vec<i64>> {
    parse_program(input)
}

fn part1(program: &[i64]) -> i64 {
    let outputs = run_with_inputs(program, &[1]);
    *outputs.last().unwrap()
}

fn part2(program: &[i64]) -> i64 {
    let outputs = run_with_inputs(program, &[5]);
    *outputs.last().unwrap()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generate(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

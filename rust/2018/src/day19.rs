use advent_2018::vm::{Machine, Program};

fn generator(input: &str) -> anyhow::Result<Program> {
    Program::parse(input)
}

fn part1(input: &Program) -> usize {
    let mut machine = Machine::new(input.ip_register);
    while machine.step_alt(&input.instructions) {}
    machine.registers[0]
}

fn part2(input: &Program) -> usize {
    let mut machine = Machine::new(input.ip_register);
    machine.registers[0] = 1;

    let mut count = 0;
    while machine.step_alt(&input.instructions) {
        count += 1;
        if count > 25 {
            break;
        }
    }

    let n = machine.registers[4];
    n + (1..=n / 2).filter(|x| n.is_multiple_of(*x)).sum::<usize>()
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

use std::num::ParseIntError;

fn generator(input: &str) -> Result<Vec<i32>, ParseIntError> {
    input.lines().map(|line| line.parse()).collect()
}

fn part1(input: &[i32]) -> usize {
    let mut input = input.to_vec();
    let mut steps = 0;
    let mut pc = 0;

    while let Some(offset) = input.get_mut(pc) {
        pc = pc.saturating_add_signed(*offset as isize);
        *offset += 1;
        steps += 1;
    }

    steps
}

fn part2(input: &[i32]) -> usize {
    let mut input = input.to_vec();
    let mut steps = 0;
    let mut pc = 0;

    while let Some(offset) = input.get_mut(pc) {
        pc = pc.saturating_add_signed(*offset as isize);

        if *offset >= 3 {
            *offset -= 1;
        } else {
            *offset += 1;
        }

        steps += 1;
    }

    steps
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

use std::num::ParseIntError;

fn generator(input: &str) -> Result<usize, ParseIntError> {
    input.parse()
}

fn part1(input: &usize) -> usize {
    let size = *input;
    let mut current_position = 0;
    let mut buffer = vec![0];
    for i in 1..2018 {
        current_position = ((current_position + size) % buffer.len()) + 1;
        buffer.insert(current_position, i);
    }

    buffer[current_position + 1]
}

fn part2(input: &usize) -> usize {
    let size = *input;
    let mut current_position = 0;
    let mut value = 0;
    for i in 1..=50_000_000 {
        current_position = ((current_position + size) % i) + 1;

        if current_position == 1 {
            value = i;
        }
    }

    value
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

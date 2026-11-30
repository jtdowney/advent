fn part1(input: &str) -> isize {
    input.chars().fold(0, |acc, c| match c {
        '(' => acc + 1,
        ')' => acc - 1,
        _ => unreachable!(),
    })
}

fn part2(input: &str) -> usize {
    input
        .chars()
        .scan(0, |state, c| {
            if *state < 0 {
                return None;
            }

            *state = match c {
                '(' => *state + 1,
                ')' => *state - 1,
                _ => unreachable!(),
            };

            Some(*state)
        })
        .count()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let p1 = part1(&input);
    let p2 = part2(&input);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

use std::fmt::Write;

fn expand(value: &str) -> String {
    let (mut acc, prev, count) = value.chars().fold(
        (String::new(), None, 0),
        |(mut acc, prev, count), c| match prev {
            Some(p) if p == c => (acc, prev, count + 1),
            Some(p) => {
                write!(&mut acc, "{count}{p}").unwrap();
                (acc, Some(c), 1)
            }
            None => (acc, Some(c), 1),
        },
    );

    if let Some(p) = prev {
        write!(&mut acc, "{count}{p}").unwrap();
    }

    acc
}

fn solve(input: &str) -> (usize, usize) {
    let after_40 = (0..40).fold(input.to_string(), |acc, _| expand(&acc));
    let p1 = after_40.len();
    let after_50 = (0..10).fold(after_40, |acc, _| expand(&acc));
    (p1, after_50.len())
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(&input);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

use anyhow::{Context, anyhow};

fn generator(input: &str) -> anyhow::Result<Vec<usize>> {
    input
        .lines()
        .next()
        .context("unable to read input")?
        .split(',')
        .map(|value| value.parse().map_err(|_| anyhow!("unable to parse number")))
        .collect()
}

fn evolve(population: &mut [usize; 9], rounds: usize) {
    for _ in 0..rounds {
        let mut next = [0; 9];
        for (cycle, &count) in population.iter().enumerate() {
            let cycle = if cycle == 0 {
                next[8] += count;
                6
            } else {
                cycle - 1
            };

            next[cycle] += count;
        }

        *population = next;
    }
}

fn solve(input: &[usize]) -> (usize, usize) {
    let mut population = input.iter().fold([0; 9], |mut acc, &cycle| {
        acc[cycle] += 1;
        acc
    });

    evolve(&mut population, 80);
    let p1 = population.iter().sum();

    evolve(&mut population, 176);
    let p2 = population.iter().sum();

    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

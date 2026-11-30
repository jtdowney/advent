use std::collections::{HashMap, HashSet};

use anyhow::bail;

#[derive(Debug)]
struct Simulation {
    width: usize,
    splitter_rows: Vec<HashSet<usize>>,
    start_x: usize,
}

fn generator(input: &str) -> anyhow::Result<Simulation> {
    let mut start = None;
    let mut width = 0;

    let splitter_rows: Vec<HashSet<usize>> = input
        .lines()
        .enumerate()
        .filter_map(|(y, line)| {
            width = line.len();
            let splitters: HashSet<usize> = line
                .chars()
                .enumerate()
                .filter_map(|(x, c)| match c {
                    '^' => Some(x),
                    'S' => {
                        start = Some((x, y));
                        None
                    }
                    _ => None,
                })
                .collect();

            (!splitters.is_empty()).then_some(splitters)
        })
        .collect();

    let Some((start_x, _)) = start else {
        bail!("No start found");
    };

    Ok(Simulation {
        width,
        splitter_rows,
        start_x,
    })
}

fn solve(input: &Simulation) -> (usize, u64) {
    let mut beams = HashMap::from([(input.start_x, 1u64)]);
    let mut split_count = 0usize;

    for splitters in &input.splitter_rows {
        let mut next = HashMap::new();

        for (x, count) in beams {
            if splitters.contains(&x) {
                split_count += 1;
                if let Some(lx) = x.checked_sub(1) {
                    *next.entry(lx).or_insert(0) += count;
                }
                if x + 1 < input.width {
                    *next.entry(x + 1).or_insert(0) += count;
                }
            } else {
                *next.entry(x).or_insert(0) += count;
            }
        }

        beams = next;
    }

    (split_count, beams.values().sum())
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

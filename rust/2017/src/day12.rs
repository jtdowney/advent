use std::collections::{HashMap, HashSet};

use anyhow::Context;

fn generator(input: &str) -> anyhow::Result<HashMap<u32, HashSet<u32>>> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(" <-> ");
            let id = parts.next().context("unable to find id")?.parse()?;
            let connected = parts
                .next()
                .context("unable to find connections")?
                .split(", ")
                .map(|id| id.parse())
                .collect::<Result<_, _>>()?;
            Ok((id, connected))
        })
        .collect()
}

fn solve(input: &HashMap<u32, HashSet<u32>>) -> (usize, usize) {
    let mut visited = HashSet::new();
    let mut p1 = 0;
    let mut components = 0;

    for &start in input.keys() {
        if visited.contains(&start) {
            continue;
        }

        let mut stack = vec![start];
        let mut size = 0;
        let mut has_zero = false;
        while let Some(node) = stack.pop() {
            if !visited.insert(node) {
                continue;
            }
            size += 1;
            if node == 0 {
                has_zero = true;
            }
            if let Some(neighbors) = input.get(&node) {
                stack.extend(neighbors.iter().copied());
            }
        }

        components += 1;
        if has_zero {
            p1 = size;
        }
    }

    (p1, components)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

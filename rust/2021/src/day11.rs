use std::collections::{HashMap, HashSet};

type Point = (i16, i16);

fn generator(input: &str) -> Option<HashMap<Point, u8>> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| c.to_digit(10).map(|n| ((x as i16, y as i16), n as u8)))
        })
        .collect()
}

fn neighbors((x, y): Point) -> impl Iterator<Item = Point> {
    [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ]
    .into_iter()
    .map(move |(dx, dy)| (x + dx, y + dy))
}

fn step(state: &mut HashMap<Point, u8>) -> usize {
    for energy in state.values_mut() {
        *energy += 1;
    }

    let mut flashed = HashSet::new();
    let mut search = state
        .iter()
        .filter(|&(_, &e)| e > 9)
        .map(|(p, _)| p)
        .cloned()
        .collect::<Vec<Point>>();
    while let Some(point) = search.pop() {
        if flashed.contains(&point) {
            continue;
        }

        flashed.insert(point);

        for neighbor in neighbors(point) {
            if let Some(energy) = state.get_mut(&neighbor) {
                *energy += 1;

                if *energy > 9 && !flashed.contains(&neighbor) {
                    search.push(neighbor);
                }
            }
        }
    }

    for &point in &flashed {
        state.insert(point, 0);
    }

    flashed.len()
}

fn solve(input: &HashMap<Point, u8>) -> (usize, usize) {
    let mut state = input.clone();
    let mut p1 = 0;
    let mut p2 = None;

    for round in 1.. {
        let flashed = step(&mut state);
        if round <= 100 {
            p1 += flashed;
        }
        if p2.is_none() && flashed == state.len() {
            p2 = Some(round);
        }
        if round >= 100 && p2.is_some() {
            break;
        }
    }

    (p1, p2.expect("part 2 set before loop exit"))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input).ok_or_else(|| anyhow::anyhow!("parsing input"))?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

use std::collections::{HashSet, VecDeque};

use itertools::iproduct;

type Point = (u32, u32);
const STARTING_POINT: Point = (1, 1);
const ENDING_POINT: Point = (31, 39);
const MAX_STEPS: usize = 50;

fn is_open_space((x, y): Point, favorite_number: u32) -> bool {
    let value = x * x + 3 * x + 2 * x * y + y + y * y + favorite_number;
    value.count_ones().is_multiple_of(2)
}

fn neighbors((x, y): Point, favorite_number: u32) -> impl Iterator<Item = Point> {
    iproduct!(-1..=1, -1..=1)
        .filter(|&(dx, dy)| dx == 0 || dy == 0)
        .filter(|&delta| delta != (0, 0))
        .map(move |(dx, dy)| (x.saturating_add_signed(dx), y.saturating_add_signed(dy)))
        .filter(move |&point| is_open_space(point, favorite_number))
}

fn solve(input: &str) -> anyhow::Result<(usize, usize)> {
    let favorite_number = input.parse()?;

    let mut search = VecDeque::from_iter([(STARTING_POINT, 0)]);
    let mut visited = HashSet::new();
    let mut p1 = None;
    let mut p2 = 0;

    while let Some((point, steps)) = search.pop_front() {
        if point == ENDING_POINT && p1.is_none() {
            p1 = Some(steps);
        }

        if p1.is_some() && steps >= MAX_STEPS {
            break;
        }

        if !visited.insert(point) {
            continue;
        }

        if steps < MAX_STEPS {
            p2 += 1;
        }

        for neighbor in neighbors(point, favorite_number) {
            search.push_back((neighbor, steps + 1));
        }
    }

    Ok((p1.unwrap(), p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(&input)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

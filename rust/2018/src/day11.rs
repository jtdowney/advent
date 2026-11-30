use std::{collections::HashMap, num::ParseIntError};

use itertools::iproduct;

type Point = (i32, i32);
type Grid = HashMap<Point, i32>;

fn power_level((x, y): Point, serial: i32) -> i32 {
    let rack_id = x + 10;
    let mut power = rack_id * y;
    power += serial;
    power *= rack_id;
    power = (power / 100) % 10;
    power - 5
}

fn generator(input: &str) -> Result<Grid, ParseIntError> {
    let serial = input.parse()?;
    let grid = iproduct!(1..=300, 1..=300)
        .map(|p| (p, power_level(p, serial)))
        .collect();
    Ok(grid)
}

fn solve(input: &Grid) -> anyhow::Result<(String, String)> {
    let cache = iproduct!(1..=300, 1..=300).fold(HashMap::new(), |mut acc, point @ (x, y)| {
        let prev: i32 = acc.get(&(x, y - 1)).cloned().unwrap_or_default();
        let row = (1..=x).map(|i| input[&(i, y)]).sum::<i32>();
        let score = prev + row;

        acc.insert(point, score);
        acc
    });

    let mut best_p1: Option<((i32, i32), i32)> = None;
    let mut best_p2: Option<((i32, i32, i32), i32)> = None;

    for (x, y) in iproduct!(1..=300, 1..=300) {
        let end = 300 - x.max(y);
        for i in 0..=end {
            let target = cache[&(x + i, y + i)];
            let top = cache.get(&(x + i, y - 1)).copied().unwrap_or_default();
            let side = cache.get(&(x - 1, y + i)).copied().unwrap_or_default();
            let overage = cache.get(&(x - 1, y - 1)).copied().unwrap_or_default();
            let score = target - top - side + overage;

            if i == 2 && best_p1.is_none_or(|(_, best)| score > best) {
                best_p1 = Some(((x, y), score));
            }
            if best_p2.is_none_or(|(_, best)| score > best) {
                best_p2 = Some(((x, y, i + 1), score));
            }
        }
    }

    let ((x1, y1), _) = best_p1.ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    let ((x2, y2, size2), _) = best_p2.ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;

    Ok((format!("{x1},{y1}"), format!("{x2},{y2},{size2}")))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

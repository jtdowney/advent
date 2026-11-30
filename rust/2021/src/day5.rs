use std::collections::HashMap;

use anyhow::Context;

type Point = (i16, i16);
type Line = (Point, Point);

fn generator(input: &str) -> anyhow::Result<Vec<Line>> {
    input
        .lines()
        .map(|line| {
            let (left, right) = line.split_once(" -> ").context("unable to split line")?;
            let (x1, y1) = left
                .split_once(',')
                .context("unable to split left points")?;
            let (x2, y2) = right
                .split_once(',')
                .context("unable to split right points")?;

            let x1 = x1.parse()?;
            let y1 = y1.parse()?;
            let x2 = x2.parse()?;
            let y2 = y2.parse()?;

            Ok(((x1, y1), (x2, y2)))
        })
        .collect()
}

fn mark_line<P>(map: &mut HashMap<Point, usize>, (x1, y1): Point, (x2, y2): Point, predicate: P)
where
    P: Fn(Point) -> bool,
{
    for y in y1.min(y2)..=y1.max(y2) {
        for x in x1.min(x2)..=x1.max(x2) {
            if predicate((x, y)) {
                *map.entry((x, y)).or_default() += 1;
            }
        }
    }
}

fn solve(input: &[Line]) -> (usize, usize) {
    let mut map = HashMap::<Point, usize>::new();
    let mut diagonals = Vec::new();

    for &(left @ (x1, y1), right @ (x2, y2)) in input {
        if x1 == x2 || y1 == y2 {
            mark_line(&mut map, left, right, |_| true);
        } else {
            diagonals.push((left, right));
        }
    }

    let p1 = map.values().filter(|&&count| count >= 2).count();

    for (left @ (x1, y1), right) in diagonals {
        mark_line(&mut map, left, right, |(x, y)| {
            (x - x1).abs() == (y - y1).abs()
        });
    }

    let p2 = map.values().filter(|&&count| count >= 2).count();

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

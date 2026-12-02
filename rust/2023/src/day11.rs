use std::collections::HashSet;

use itertools::Itertools;

type Point = (i64, i64);
type Map = HashSet<Point>;

fn generator(input: &str) -> Map {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| {
                if c == '#' {
                    Some((x as i64, y as i64))
                } else {
                    None
                }
            })
        })
        .collect()
}

fn solve(map: &Map) -> Option<(i64, i64)> {
    let maxx = map.iter().map(|&(x, _)| x).max()?;
    let maxy = map.iter().map(|&(_, y)| y).max()?;
    let emptyx = (0..=maxx)
        .filter(|&search| !map.iter().any(|&(x, _)| x == search))
        .collect_vec();
    let emptyy = (0..=maxy)
        .filter(|&search| !map.iter().any(|&(_, y)| y == search))
        .collect_vec();

    let galaxies = map
        .iter()
        .map(|&(x, y)| {
            let dx = emptyx.iter().filter(|&&ex| ex < x).count() as i64;
            let dy = emptyy.iter().filter(|&&ey| ey < y).count() as i64;
            (x, y, dx, dy)
        })
        .collect_vec();

    let (p1, p2) = galaxies.iter().array_combinations().fold(
        (0, 0),
        |(p1, p2), [(ax, ay, adx, ady), (bx, by, bdx, bdy)]| {
            let base = (ax - bx).abs() + (ay - by).abs();
            let empty = (adx - bdx).abs() + (ady - bdy).abs();
            (p1 + base + empty, p2 + base + empty * 999_999)
        },
    );

    Some((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data).ok_or_else(|| anyhow::anyhow!("no solution"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

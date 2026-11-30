use std::collections::{HashMap, HashSet};

type Point = (i16, i16);

fn generator(input: &str) -> Option<HashMap<Point, u16>> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| c.to_digit(10).map(|n| ((x as i16, y as i16), n as u16)))
        })
        .collect()
}

fn neighbors((x, y): Point) -> impl Iterator<Item = Point> {
    [(0, -1), (-1, 0), (1, 0), (0, 1)]
        .into_iter()
        .map(move |(dx, dy)| (x + dx, y + dy))
}

fn low_points(input: &HashMap<Point, u16>) -> impl Iterator<Item = Point> + '_ {
    input
        .iter()
        .filter(|&(&point, &height)| {
            neighbors(point)
                .filter_map(|neighbor| input.get(&neighbor))
                .all(|&neighbor_height| neighbor_height > height)
        })
        .map(|(&point, _)| point)
}

fn basin_size(start: Point, input: &HashMap<Point, u16>) -> usize {
    let mut visited = HashSet::new();
    let mut search = vec![start];

    while let Some(point) = search.pop() {
        visited.insert(point);

        let basin_neighbors = neighbors(point).filter(|neighbor| {
            match (visited.contains(neighbor), input.get(neighbor)) {
                (true, _) => false,
                (_, Some(&h)) => h < 9,
                _ => false,
            }
        });

        search.extend(basin_neighbors);
    }

    visited.len()
}

fn solve(input: &HashMap<Point, u16>) -> (u16, usize) {
    let mut p1 = 0;
    let mut basin_sizes = Vec::new();

    for point in low_points(input) {
        p1 += input[&point] + 1;
        basin_sizes.push(basin_size(point, input));
    }

    basin_sizes.sort_unstable();
    let p2 = basin_sizes.into_iter().rev().take(3).product();

    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input).ok_or_else(|| anyhow::anyhow!("parsing input"))?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

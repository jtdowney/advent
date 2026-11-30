use std::collections::HashMap;

use itertools::{Itertools, iproduct};

type Point = (i16, i16);
type Grid = HashMap<Point, char>;
type Location = (Point, i16);

fn generator(input: &str) -> Grid {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| ((x as i16, y as i16), c))
        })
        .collect()
}

fn part_number_locations(grid: &Grid) -> Vec<Location> {
    let (startx, endx) = grid.keys().map(|&(x, _)| x).minmax().into_option().unwrap();
    let (starty, endy) = grid.keys().map(|&(_, y)| y).minmax().into_option().unwrap();

    let (_, locations) = iproduct!(starty..=endy, startx..=endx)
        .map(|(y, x)| (x, y))
        .fold((None, vec![]), |(current, mut acc), point @ (x, _)| {
            match grid.get(&point) {
                Some(c) if c.is_ascii_digit() => {
                    if current.is_none() {
                        return (Some(point), acc);
                    }
                }
                _ => {
                    if let Some(start @ (startx, _)) = current {
                        let length = x - startx;
                        acc.push((start, length));
                        return (None, acc);
                    }
                }
            }

            (current, acc)
        });

    locations
}

fn part_number_neighbors(((startx, y), length): Location) -> Vec<Point> {
    let endx = startx + length - 1;
    (startx..=endx).fold(Vec::with_capacity(8), |mut acc, x| {
        acc.push((x, y - 1));
        acc.push((x, y + 1));

        if x == startx {
            acc.push((x - 1, y - 1));
            acc.push((x - 1, y));
            acc.push((x - 1, y + 1));
        }

        if x == endx {
            acc.push((x + 1, y - 1));
            acc.push((x + 1, y));
            acc.push((x + 1, y + 1));
        }

        acc
    })
}

fn part_number_symbols(location: Location, grid: &Grid) -> impl Iterator<Item = Point> + '_ {
    let neighbors = part_number_neighbors(location);
    neighbors.into_iter().filter(|neighbor| {
        grid.get(neighbor)
            .map(|&c| !c.is_ascii_digit() && c != '.')
            .unwrap_or_default()
    })
}

fn part_number(((startx, y), length): Location, grid: &Grid) -> Option<u32> {
    let endx = startx + length - 1;
    (startx..=endx)
        .map(|x| grid.get(&(x, y)))
        .collect::<Option<String>>()?
        .parse()
        .ok()
}

fn solve(input: &Grid) -> Option<(u32, u32)> {
    let locations = part_number_locations(input);
    let mut p1 = 0;
    let mut gears: HashMap<Point, Vec<u32>> = HashMap::new();

    for location in locations {
        let mut has_symbol = false;
        let mut star_points = Vec::new();

        for point in part_number_symbols(location, input) {
            has_symbol = true;
            if input.get(&point) == Some(&'*') {
                star_points.push(point);
            }
        }

        if has_symbol {
            let num = part_number(location, input)?;
            p1 += num;
            for point in star_points {
                gears.entry(point).or_default().push(num);
            }
        }
    }

    let p2 = gears
        .into_values()
        .filter(|nums| nums.len() == 2)
        .map(|nums| nums[0] * nums[1])
        .sum();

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

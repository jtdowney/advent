use std::{
    collections::HashMap,
    fmt::{self, Display},
};

use anyhow::bail;
use itertools::Itertools;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Cell {
    Open,
    Tree,
    Lumberyard,
}

impl Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Cell::Open => '.',
            Cell::Tree => '|',
            Cell::Lumberyard => '#',
        };

        write!(f, "{}", c)
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Grid(Vec<Vec<Cell>>);

impl Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Grid(cells) = self;
        for row in cells {
            for cell in row {
                write!(f, "{}", cell)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl Grid {
    fn neighbors(&self, x: usize, y: usize) -> impl Iterator<Item = Cell> + '_ {
        let Grid(cells) = self;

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
        .filter_map(move |(dx, dy)| {
            let x = x.checked_add_signed(dx);
            let y = y.checked_add_signed(dy);

            let (x, y) = x.zip(y)?;
            if x >= cells[0].len() || y >= cells.len() {
                None
            } else {
                Some(cells[y][x])
            }
        })
    }

    fn next(self) -> Self {
        let Grid(ref cells) = self;
        let mut next = cells.clone();

        for (y, row) in cells.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let neighbors = self.neighbors(x, y).counts();
                // dbg!(cell, &neighbors);

                next[y][x] = match cell {
                    Cell::Open => {
                        if neighbors.get(&Cell::Tree).copied().unwrap_or_default() >= 3 {
                            Cell::Tree
                        } else {
                            Cell::Open
                        }
                    }
                    Cell::Tree => {
                        if neighbors
                            .get(&Cell::Lumberyard)
                            .copied()
                            .unwrap_or_default()
                            >= 3
                        {
                            Cell::Lumberyard
                        } else {
                            Cell::Tree
                        }
                    }
                    Cell::Lumberyard => {
                        if neighbors
                            .get(&Cell::Lumberyard)
                            .copied()
                            .unwrap_or_default()
                            >= 1
                            && neighbors.get(&Cell::Tree).copied().unwrap_or_default() >= 1
                        {
                            Cell::Lumberyard
                        } else {
                            Cell::Open
                        }
                    }
                }
            }
        }

        Grid(next)
    }
}

fn generator(input: &str) -> anyhow::Result<Grid> {
    let cells = input
        .lines()
        .enumerate()
        .map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(|(x, c)| {
                    Ok(match c {
                        '.' => Cell::Open,
                        '|' => Cell::Tree,
                        '#' => Cell::Lumberyard,
                        _ => bail!("Invalid input at ({}, {}): {}", x, y, c),
                    })
                })
                .collect::<Result<Vec<Cell>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Grid(cells))
}

fn resource_value(grid: &Grid) -> usize {
    let Grid(cells) = grid;
    let counts = cells.iter().flatten().counts();
    counts.get(&Cell::Tree).copied().unwrap_or_default()
        * counts.get(&Cell::Lumberyard).copied().unwrap_or_default()
}

fn solve(input: &Grid) -> (usize, usize) {
    let mut grid = input.clone();
    let mut seen = HashMap::new();
    let mut p1 = None;
    let mut cycle = None;

    for i in 0.. {
        if i == 10 {
            p1 = Some(resource_value(&grid));
        }

        if let Some(&prev) = seen.get(&grid) {
            cycle = Some((prev, i));
            break;
        }

        seen.insert(grid.clone(), i);
        grid = grid.next();
    }

    let (prev, i) = cycle.unwrap();
    let cycle_len = i - prev;

    let p1 = p1.unwrap_or_else(|| {
        let rem_10 = (10 - i) % cycle_len;
        let mut g = grid.clone();
        for _ in 0..rem_10 {
            g = g.next();
        }
        resource_value(&g)
    });

    let remaining = (1_000_000_000 - i) % cycle_len;
    for _ in 0..remaining {
        grid = grid.next();
    }

    let p2 = resource_value(&grid);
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

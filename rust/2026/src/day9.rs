use std::{collections::HashMap, iter};

use anyhow::{Context, bail};
use itertools::Itertools;

type Point = (i16, i16);
type Grid = HashMap<Point, Tile>;

const NEIGHBORS: [Point; 4] = [(0, -1), (0, 1), (1, 0), (-1, 0)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    SouthEast,
    SouthWest,
    NorthEast,
    NorthWest,
}

impl Tile {
    const TRACES: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::SouthEast,
        Self::SouthWest,
        Self::NorthEast,
        Self::NorthWest,
    ];

    fn connections(self) -> &'static [Point] {
        match self {
            Self::Vertical => &[(0, -1), (0, 1)],
            Self::Horizontal => &[(1, 0), (-1, 0)],
            Self::SouthEast => &[(0, 1), (1, 0)],
            Self::SouthWest => &[(0, 1), (-1, 0)],
            Self::NorthEast => &[(0, -1), (1, 0)],
            Self::NorthWest => &[(0, -1), (-1, 0)],
            Self::Obstruction | Self::Damaged => &[],
        }
    }

    fn connects(self, offset: Point) -> bool {
        self.connections().contains(&offset)
    }

    fn print_time(self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::SouthEast => 5,
            Self::SouthWest => 7,
            Self::NorthEast => 11,
            Self::NorthWest => 13,
            Self::Obstruction | Self::Damaged => 0,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::SouthEast),
            '7' => Ok(Self::SouthWest),
            'L' => Ok(Self::NorthEast),
            'J' => Ok(Self::NorthWest),
            _ => bail!("invalid tile: {value}"),
        }
    }
}

fn generator(input: &str) -> anyhow::Result<Grid> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| Ok(((x as i16, y as i16), Tile::try_from(c)?)))
        })
        .collect()
}

fn fits_neighbors(grid: &Grid, (x, y): Point, candidate: Tile) -> bool {
    NEIGHBORS
        .into_iter()
        .all(|(dx, dy)| match grid.get(&(x + dx, y + dy)) {
            Some(Tile::Damaged) => true,
            Some(other) => candidate.connects((dx, dy)) == other.connects((-dx, -dy)),
            None => !candidate.connects((dx, dy)),
        })
}

fn fix(grid: &Grid, point: Point) -> Option<Tile> {
    Tile::TRACES
        .into_iter()
        .filter(|&candidate| fits_neighbors(grid, point, candidate))
        .exactly_one()
        .ok()
}

fn closes_short_loop(
    grid: &Grid,
    start @ (x, y): Point,
    candidate: Tile,
    total_traces: usize,
) -> bool {
    let [(dx0, dy0), (dx1, dy1)] = candidate.connections() else {
        return false;
    };

    if matches!(grid.get(&(x + dx0, y + dy0)), None | Some(Tile::Damaged))
        || matches!(grid.get(&(x + dx1, y + dy1)), None | Some(Tile::Damaged))
    {
        return false;
    }

    iter::successors(
        Some((start, (x + dx0, y + dy0))),
        |&(prev, curr @ (x, y))| {
            if curr == start {
                return None;
            }

            grid.get(&curr)?
                .connections()
                .iter()
                .map(|&(dx, dy)| (curr, (x + dx, y + dy)))
                .find(|&(_, next)| next != prev)
        },
    )
    .enumerate()
    .any(|(steps, (_, curr))| curr == start && steps + 1 < total_traces)
}

fn candidates(grid: &Grid, point: Point, total_traces: usize) -> ([Tile; 6], usize) {
    let mut out = [Tile::Obstruction; 6];
    let mut len = 0;
    for candidate in Tile::TRACES {
        if fits_neighbors(grid, point, candidate)
            && !closes_short_loop(grid, point, candidate, total_traces)
        {
            out[len] = candidate;
            len += 1;
        }
    }

    (out, len)
}

fn solve(mut grid: Grid, damaged: &[Point], total_traces: usize) -> Option<Grid> {
    loop {
        let mut best: Option<(Point, [Tile; 6], usize)> = None;
        let mut placed_forced = false;

        for &point in damaged {
            if grid.get(&point) != Some(&Tile::Damaged) {
                continue;
            }

            let (choices, len) = candidates(&grid, point, total_traces);
            match len {
                0 => return None,
                1 => {
                    grid.insert(point, choices[0]);
                    placed_forced = true;
                    break;
                }
                _ => {
                    if best.as_ref().is_none_or(|&(_, _, best_len)| len < best_len) {
                        best = Some((point, choices, len));
                    }
                }
            }
        }

        if placed_forced {
            continue;
        }

        let Some((point, choices, len)) = best else {
            return Some(grid);
        };

        let solved = choices[..len].iter().copied().find_map(|tile| {
            let mut next = grid.clone();
            next.insert(point, tile);
            solve(next, damaged, total_traces)
        });
        return solved;
    }
}

fn score(grid: Grid) -> usize {
    grid.iter()
        .map(|(&(x, y), tile)| tile.print_time() * (1 + y as usize + 1000 * x as usize))
        .sum()
}

fn repair(input: &Grid) -> Grid {
    iter::successors(Some(input.clone()), |grid| {
        let next = grid
            .iter()
            .map(|(&point, &tile)| match tile {
                Tile::Damaged => (point, fix(grid, point).unwrap_or(tile)),
                _ => (point, tile),
            })
            .collect();

        (next != *grid).then_some(next)
    })
    .last()
    .unwrap_or_default()
}

fn part1(input: &Grid) -> usize {
    score(repair(input))
}

fn part2(input: &Grid) -> Option<usize> {
    let grid = repair(input);
    let total_traces = grid
        .values()
        .copied()
        .filter(|&tile| tile != Tile::Obstruction)
        .count();
    let damaged = grid
        .iter()
        .filter(|&(_, &tile)| tile == Tile::Damaged)
        .map(|(&point, _)| point)
        .sorted_unstable_by_key(|&(x, y)| (y, x))
        .collect::<Vec<_>>();

    solve(grid, &damaged, total_traces).map(score)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data).context("failed to compute part 2")?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE1: &str = "\
F-7
|#|
L-J";

    const SAMPLE2: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

    const SAMPLE3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(SAMPLE1).unwrap()), 50_104);
        assert_eq!(part1(&generator(SAMPLE2).unwrap()), 290_521);
        assert_eq!(part1(&generator(SAMPLE3).unwrap()), 1_853_455);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(SAMPLE1).unwrap()), Some(50_104));
        assert_eq!(part2(&generator(SAMPLE2).unwrap()), Some(662_985));
        assert_eq!(part2(&generator(SAMPLE3).unwrap()), Some(2_663_193));
    }
}

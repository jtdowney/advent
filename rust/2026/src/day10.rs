use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    iter,
};

use anyhow::{Context, bail};
use itertools::Itertools;
use z3::{Optimize, SatResult, ast::Real};

type Point = (i16, i16);
type Region = HashMap<Point, Tile>;

const NEIGHBORS: [Point; 4] = [(0, -1), (0, 1), (1, 0), (-1, 0)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Path),
            '#' => Ok(Self::Crystal),
            '@' => Ok(Self::Robot),
            'S' => Ok(Self::Shelter),
            _ => bail!("invalid tile: {value}"),
        }
    }
}

struct Assignment {
    robot: usize,
    shelter: usize,
    dist: i64,
    var: Real,
}

fn generator(input: &str) -> anyhow::Result<Vec<Region>> {
    input
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            block
                .lines()
                .enumerate()
                .flat_map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .map(move |(x, c)| Ok(((x as i16, y as i16), Tile::try_from(c)?)))
                })
                .collect()
        })
        .collect()
}

fn tiles_of(region: &Region, target: Tile) -> Vec<Point> {
    region
        .iter()
        .filter(|&(_, &tile)| tile == target)
        .map(|(&point, _)| point)
        .collect()
}

fn distances_from(
    region: &Region,
    starts: impl IntoIterator<Item = Point>,
) -> HashMap<Point, usize> {
    let initial: Vec<_> = starts.into_iter().collect();
    let mut visited: HashSet<_> = initial.iter().copied().collect();

    iter::successors((!initial.is_empty()).then_some(initial), |frontier| {
        let next = frontier
            .iter()
            .flat_map(|&(x, y)| NEIGHBORS.map(|(dx, dy)| (x + dx, y + dy)))
            .filter(|next| matches!(region.get(next), Some(&tile) if tile != Tile::Crystal))
            .filter(|&next| visited.insert(next))
            .collect::<Vec<_>>();

        (!next.is_empty()).then_some(next)
    })
    .enumerate()
    .flat_map(|(dist, layer)| layer.into_iter().map(move |point| (point, dist)))
    .collect()
}

fn min_region_steps(region: &Region) -> Option<usize> {
    let robots = tiles_of(region, Tile::Robot);
    let shelters = tiles_of(region, Tile::Shelter);

    if robots.is_empty() {
        return Some(0);
    }

    let assignments: Vec<_> = robots
        .iter()
        .enumerate()
        .flat_map(|(robot, &start)| {
            let dists = distances_from(region, [start]);
            shelters
                .iter()
                .enumerate()
                .filter_map(move |(shelter, point)| {
                    Some(Assignment {
                        robot,
                        shelter,
                        dist: *dists.get(point)? as i64,
                        var: Real::new_const(format!("x_{robot}_{shelter}")),
                    })
                })
        })
        .collect();

    let opt = Optimize::new();
    let zero = Real::from_rational(0, 1);
    let one = Real::from_rational(1, 1);

    assignments.iter().for_each(|a| {
        opt.assert(a.var.ge(&zero));
        opt.assert(a.var.le(&one));
    });

    (0..robots.len()).for_each(|robot| {
        let assigned = assignments
            .iter()
            .filter(|a| a.robot == robot)
            .map(|a| a.var.clone())
            .sum::<Real>();
        opt.assert(assigned.eq(&one));
    });

    (0..shelters.len()).for_each(|shelter| {
        let assigned = assignments
            .iter()
            .filter(|a| a.shelter == shelter)
            .map(|a| a.var.clone())
            .sum::<Real>();
        opt.assert(assigned.le(&one));
    });

    let total = assignments
        .iter()
        .map(|a| &a.var * Real::from_rational(a.dist, 1))
        .sum::<Real>();
    opt.minimize(&total);

    match opt.check(&[]) {
        SatResult::Sat => {
            let (num, den) = opt.get_model()?.eval(&total, false)?.as_rational()?;
            (den == 1 && num >= 0).then_some(num as usize)
        }
        _ => None,
    }
}

fn step_broadcast(region: &Region, robots: &[Point], (dx, dy): Point) -> Vec<Point> {
    let mut next = robots
        .iter()
        .copied()
        .sorted_unstable_by_key(|&(x, y)| -(x * dx + y * dy))
        .fold(Vec::with_capacity(robots.len()), |mut moved, (x, y)| {
            let target = (x + dx, y + dy);
            let open = matches!(region.get(&target), Some(&tile) if tile != Tile::Crystal);
            let pos = if open && !moved.contains(&target) {
                target
            } else {
                (x, y)
            };
            moved.push(pos);
            moved
        });
    next.sort_unstable();
    next
}

fn min_remaining_steps(
    robots: &[Point],
    shelter_distances: &HashMap<Point, usize>,
) -> Option<usize> {
    robots
        .iter()
        .map(|point| shelter_distances.get(point).copied())
        .try_fold(0usize, |max_dist, dist| Some(max_dist.max(dist?)))
}

fn min_broadcast_steps(region: &Region) -> Option<usize> {
    let mut positions = tiles_of(region, Tile::Robot);
    positions.sort_unstable();

    let shelters = tiles_of(region, Tile::Shelter);

    if positions.len() > shelters.len() {
        return None;
    }

    let shelter_distances = distances_from(region, shelters);
    let remaining = min_remaining_steps(&positions, &shelter_distances)?;
    let mut current = BinaryHeap::from([Reverse((remaining, remaining, positions.clone()))]);
    let mut best_steps = HashMap::from([(positions, 0)]);

    iter::from_fn(|| {
        let Reverse((estimated_total, remaining, positions)) = current.pop()?;
        if remaining == 0 {
            return Some(Some(estimated_total));
        }

        let steps = estimated_total - remaining;
        if steps <= best_steps[&positions] {
            NEIGHBORS
                .into_iter()
                .map(|direction| step_broadcast(region, &positions, direction))
                .for_each(|next_positions| {
                    let next_steps = steps + 1;
                    if best_steps
                        .get(&next_positions)
                        .is_none_or(|&best| next_steps < best)
                        && let Some(next_remaining) =
                            min_remaining_steps(&next_positions, &shelter_distances)
                    {
                        best_steps.insert(next_positions.clone(), next_steps);
                        current.push(Reverse((
                            next_steps + next_remaining,
                            next_remaining,
                            next_positions,
                        )));
                    }
                });
        }

        Some(None)
    })
    .flatten()
    .next()
}

fn part1(input: &[Region]) -> Option<u128> {
    input
        .iter()
        .map(|region| Some(min_region_steps(region)? as u128))
        .product()
}

fn part2(input: &[Region]) -> Option<u128> {
    input
        .iter()
        .map(|region| Some(min_broadcast_steps(region)? as u128))
        .product()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data).context("failed to compute part 1")?;
    let p2 = part2(&data).context("failed to compute part 2")?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_regions() {
        let regions = generator(SAMPLE).unwrap();
        assert_eq!(min_region_steps(&regions[0]), Some(28));
        assert_eq!(min_region_steps(&regions[1]), Some(36));
        assert_eq!(min_region_steps(&regions[2]), Some(48));
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(SAMPLE).unwrap()), Some(48_384));
    }

    #[test]
    fn test_broadcast_regions() {
        let regions = generator(SAMPLE).unwrap();
        assert_eq!(min_broadcast_steps(&regions[0]), Some(21));
        assert_eq!(min_broadcast_steps(&regions[1]), Some(16));
        assert_eq!(min_broadcast_steps(&regions[2]), Some(34));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(SAMPLE).unwrap()), Some(11_424));
    }
}

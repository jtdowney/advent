use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use anyhow::Context;
use itertools::{Itertools, iproduct};

#[derive(Debug, PartialEq, Copy, Clone, Eq, Hash, PartialOrd, Ord)]
struct Point(i32, i32);

impl Point {
    fn distance(&self, Point(ox, oy): Point) -> i32 {
        let &Point(sx, sy) = self;
        (sx - ox).abs() + (sy - oy).abs()
    }
}

impl FromStr for Point {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parts = s.split(',');
        let x = parts.next().context("unable to get part")?.trim().parse()?;
        let y = parts.next().context("unable to get part")?.trim().parse()?;

        Ok(Point(x, y))
    }
}

fn generator(input: &str) -> anyhow::Result<Vec<Point>> {
    input.lines().map(|line| line.parse()).collect()
}

fn solve(input: &[Point]) -> anyhow::Result<(usize, usize)> {
    let (startx, endx) = input
        .iter()
        .copied()
        .map(|Point(x, _)| x)
        .minmax()
        .into_option()
        .unwrap();
    let (starty, endy) = input
        .iter()
        .copied()
        .map(|Point(_, y)| y)
        .minmax()
        .into_option()
        .unwrap();

    let mut areas = HashMap::new();
    let mut edge_points = HashSet::new();
    let mut p2 = 0;

    for (x, y) in iproduct!(startx..=endx, starty..=endy) {
        let point = Point(x, y);
        let mut best1_dist = i32::MAX;
        let mut best1_point = None;
        let mut best2_dist = i32::MAX;
        let mut total_dist = 0;

        for &p in input {
            let d = point.distance(p);
            total_dist += d;
            if d < best1_dist {
                best2_dist = best1_dist;
                best1_dist = d;
                best1_point = Some(p);
            } else if d < best2_dist {
                best2_dist = d;
            }
        }

        if total_dist < 10_000 {
            p2 += 1;
        }

        if best1_dist < best2_dist
            && let Some(closest) = best1_point
        {
            *areas.entry(closest).or_insert(0) += 1;
            if x == startx || x == endx || y == starty || y == endy {
                edge_points.insert(closest);
            }
        }
    }

    let p1 = areas
        .into_iter()
        .filter(|(point, _)| !edge_points.contains(point))
        .map(|(_, count)| count)
        .max()
        .ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;

    Ok((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

use std::{collections::HashMap, iter};

use anyhow::Context;
use take_until::TakeUntilExt;

type Point = (i32, i32);

const DIRECTIONS: [Point; 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn neighbors_in_direction((x, y): Point, (dx, dy): Point) -> impl Iterator<Item = Point> {
    iter::successors(Some((x + dx, y + dy)), move |(x, y)| Some((x + dx, y + dy)))
}

fn generator(input: &str) -> anyhow::Result<HashMap<Point, u32>> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().map(move |(x, c)| {
                let value = c.to_digit(10)?;
                Some(((x as i32, y as i32), value))
            })
        })
        .collect::<Option<_>>()
        .context("reading input")
}

fn part1(input: &HashMap<Point, u32>) -> usize {
    input
        .iter()
        .filter(|&(point, h)| {
            DIRECTIONS.iter().any(|&delta| {
                neighbors_in_direction(*point, delta)
                    .take_while(|neighbor| input.contains_key(neighbor))
                    .all(|neighbor| input[&neighbor] < *h)
            })
        })
        .count()
}

fn part2(input: &HashMap<Point, u32>) -> Option<usize> {
    input
        .iter()
        .map(|(point, h)| {
            DIRECTIONS
                .iter()
                .map(|&delta| {
                    neighbors_in_direction(*point, delta)
                        .take_while(|neighbor| input.contains_key(neighbor))
                        .take_until(|neighbor| input[neighbor] >= *h)
                        .count()
                })
                .product::<usize>()
        })
        .max()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

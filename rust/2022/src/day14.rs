use std::collections::HashSet;

use anyhow::anyhow;
use itertools::{Itertools, iproduct};
use nom::{
    Finish, IResult, Parser,
    bytes::complete::tag,
    character::complete::{char, i16, line_ending},
    multi::separated_list1,
    sequence::separated_pair,
};

type Point = (i16, i16);
type Grid = HashSet<Point>;

const DROP_POINT: Point = (500, 0);

fn parse_input(input: &str) -> IResult<&str, Vec<Vec<Point>>> {
    let parse_point = separated_pair(i16, char(','), i16);
    let parse_line = separated_list1(tag(" -> "), parse_point);
    separated_list1(line_ending, parse_line).parse(input)
}

fn generator(input: &str) -> anyhow::Result<Grid> {
    let lines = parse_input(input)
        .finish()
        .map_err(|e| anyhow!("error parsing: {}", e))
        .map(|(_, o)| o)?;
    let grid = lines
        .into_iter()
        .flat_map(|line| {
            line.into_iter()
                .tuple_windows()
                .flat_map(|((ax, ay), (bx, by))| {
                    let sx = ax.min(bx);
                    let ex = ax.max(bx);
                    let sy = ay.min(by);
                    let ey = ay.max(by);
                    iproduct!(sx..=ex, sy..=ey)
                })
        })
        .collect();

    Ok(grid)
}

fn solve(input: &Grid) -> (usize, usize) {
    let mut grid = input.clone();
    let maxy = grid.iter().map(|&(_, y)| y).max().unwrap();
    let floor = maxy + 2;
    let mut p1 = None;

    for round in 1.. {
        let mut position = DROP_POINT;
        loop {
            let (x, y) = position;
            let next_position = [(0, 1), (-1, 1), (1, 1)]
                .iter()
                .map(|(dx, dy)| (x + dx, y + dy))
                .take_while(|&(_, y)| y < floor)
                .find(|p| !grid.contains(p));
            if let Some(next) = next_position {
                position = next;
            } else {
                if p1.is_none() && position.1 >= maxy {
                    p1 = Some(round - 1);
                }
                grid.insert(position);
                if position == DROP_POINT {
                    return (p1.unwrap_or(round - 1), round);
                }
                break;
            }
        }
    }

    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

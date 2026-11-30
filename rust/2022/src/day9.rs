use std::{collections::HashSet, iter};

use anyhow::bail;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, space1, u32},
    combinator::{map, value},
    sequence::separated_pair,
};

#[derive(Copy, Clone, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Copy, Clone, Debug)]
struct Instruction {
    direction: Direction,
    count: usize,
}

type Point = (i32, i32);

#[derive(Default)]
struct State {
    knots: [Point; 10],
    visited_p1: HashSet<Point>,
    visited_p2: HashSet<Point>,
}

fn parse_direction(input: &str) -> IResult<&str, Direction> {
    alt((
        value(Direction::Up, char('U')),
        value(Direction::Down, char('D')),
        value(Direction::Left, char('L')),
        value(Direction::Right, char('R')),
    ))
    .parse(input)
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    map(
        separated_pair(parse_direction, space1, u32),
        |(direction, count)| Instruction {
            direction,
            count: count as usize,
        },
    )
    .parse(input)
}

fn generator(input: &str) -> anyhow::Result<Vec<Instruction>> {
    input
        .lines()
        .map(|line| match parse_instruction(line) {
            Ok((_, i)) => Ok(i),
            Err(e) => bail!("error parsing{:?}: {}", line, e),
        })
        .collect()
}

fn neighbors((x, y): Point) -> impl Iterator<Item = Point> {
    [
        (-1, 1),
        (0, 1),
        (1, 1),
        (-1, 0),
        (1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ]
    .iter()
    .map(move |&(dx, dy)| (x + dx, y + dy))
}

fn is_touching(left: Point, right: Point) -> bool {
    if left == right {
        return true;
    }

    neighbors(left).any(|n| n == right)
}

fn move_knot(mut state: State, direction: Direction) -> State {
    let (hx, hy) = state.knots[0];
    state.knots[0] = match direction {
        Direction::Up => (hx, hy + 1),
        Direction::Down => (hx, hy - 1),
        Direction::Left => (hx - 1, hy),
        Direction::Right => (hx + 1, hy),
    };

    for i in 1..state.knots.len() {
        let head @ (hx, hy) = state.knots[i - 1];
        let tail = state.knots[i];

        if is_touching(head, tail) {
            continue;
        }

        let candidates = neighbors(tail)
            .filter(|&nt| is_touching(nt, head))
            .collect::<Vec<_>>();
        let best = candidates.iter().find(|&(nx, ny)| *nx == hx || *ny == hy);
        state.knots[i] = match best {
            Some(&p) => p,
            None => candidates[0],
        };
    }

    state.visited_p1.insert(state.knots[1]);
    state.visited_p2.insert(state.knots[9]);
    state
}

fn solve(input: &[Instruction]) -> (usize, usize) {
    let state = input.iter().fold(
        State::default(),
        |state, &Instruction { direction, count }| {
            iter::repeat_n(direction, count).fold(state, move_knot)
        },
    );

    (state.visited_p1.len(), state.visited_p2.len())
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

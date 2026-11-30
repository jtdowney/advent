use std::{ops::Add, str::FromStr};

use anyhow::{Context, Result, bail};

#[derive(Copy, Clone)]
enum Action {
    North,
    South,
    East,
    West,
    Left,
    Right,
    Forward,
}

impl FromStr for Action {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instruction = match s {
            "N" => Action::North,
            "S" => Action::South,
            "E" => Action::East,
            "W" => Action::West,
            "L" => Action::Left,
            "R" => Action::Right,
            "F" => Action::Forward,
            _ => bail!("Unknown action: {}", s),
        };

        Ok(instruction)
    }
}

#[derive(Copy, Clone)]
struct Instruction(Action, i32);

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (a, b) = s.split_at(1);
        let action = a.parse().context("Failed to parse action")?;
        let argument = b.parse().context("Failed to parse argument")?;
        let operation = Instruction(action, argument);
        Ok(operation)
    }
}

#[derive(Copy, Clone)]
struct Point(i32, i32);

impl Add<Instruction> for Point {
    type Output = Point;

    fn add(self, rhs: Instruction) -> Self::Output {
        let Point(x, y) = self;
        match rhs {
            Instruction(Action::North, arg) => Point(x, y - arg),
            Instruction(Action::South, arg) => Point(x, y + arg),
            Instruction(Action::East, arg) => Point(x + arg, y),
            Instruction(Action::West, arg) => Point(x - arg, y),
            _ => unimplemented!(),
        }
    }
}

impl Point {
    fn rotate(&self, degrees: i32) -> Point {
        let Point(x, y) = *self;
        match degrees {
            0 => Point(x, y),
            90 | -270 => Point(-y, x),
            180 | -180 => Point(-x, -y),
            270 | -90 => Point(y, -x),
            _ => unreachable!("Invalid rotation: {}", degrees),
        }
    }
}

#[derive(Copy, Clone)]
struct Ship {
    position: Point,
    direction: Point,
}

impl Add<Instruction> for Ship {
    type Output = Ship;

    fn add(self, rhs: Instruction) -> Self::Output {
        match rhs {
            Instruction(Action::Left, arg) => Ship {
                direction: self.direction.rotate(-arg),
                ..self
            },
            Instruction(Action::Right, arg) => Ship {
                direction: self.direction.rotate(arg),
                ..self
            },
            Instruction(Action::Forward, arg) => {
                let Point(px, py) = self.position;
                let Point(dx, dy) = self.direction;
                Ship {
                    position: Point(px + dx * arg, py + dy * arg),
                    ..self
                }
            }
            _ => unimplemented!(),
        }
    }
}

fn generator(input: &str) -> Result<Vec<Instruction>> {
    input
        .lines()
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse instructions")
}

fn part1(input: &[Instruction]) -> i32 {
    let state = Ship {
        position: Point(0, 0),
        direction: Point(1, 0),
    };

    let ship = input
        .iter()
        .fold(state, |ship, &instruction| match instruction {
            Instruction(Action::Left, _)
            | Instruction(Action::Right, _)
            | Instruction(Action::Forward, _) => ship + instruction,
            _ => Ship {
                position: ship.position + instruction,
                ..ship
            },
        });

    let Point(x, y) = ship.position;
    x.abs() + y.abs()
}

fn part2(input: &[Instruction]) -> i32 {
    let state = Ship {
        position: Point(0, 0),
        direction: Point(10, -1),
    };

    let ship = input
        .iter()
        .fold(state, |ship, &instruction| match instruction {
            Instruction(Action::Left, _)
            | Instruction(Action::Right, _)
            | Instruction(Action::Forward, _) => ship + instruction,
            _ => Ship {
                direction: ship.direction + instruction,
                ..ship
            },
        });

    let Point(x, y) = ship.position;
    x.abs() + y.abs()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

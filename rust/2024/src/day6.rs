use std::{
    collections::{HashMap, HashSet},
    ops::Add,
};

use rayon::prelude::*;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
struct Point(i32, i32);

impl Add<Direction> for Point {
    type Output = Self;

    fn add(self, direction: Direction) -> Self::Output {
        let Point(x, y) = self;
        match direction {
            Direction::Up => Point(x, y - 1),
            Direction::Down => Point(x, y + 1),
            Direction::Left => Point(x - 1, y),
            Direction::Right => Point(x + 1, y),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
enum Direction {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn next(self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Cell {
    Free,
    Obstruction,
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '.' | '^' => Cell::Free,
            '#' => Cell::Obstruction,
            _ => unimplemented!("Unexpected character: {}", c),
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Simulation {
    cells: HashMap<Point, Cell>,
    visited: HashSet<(Point, Direction)>,
    position: Point,
    direction: Direction,
    looping: bool,
}

impl Simulation {
    fn step(&mut self) -> bool {
        self.looping = !self.visited.insert((self.position, self.direction));
        let next = self.position + self.direction;
        match self.cells.get(&next) {
            Some(Cell::Free) => self.position = next,
            Some(Cell::Obstruction) => self.direction = self.direction.next(),
            None => return true,
        }

        false
    }

    fn run(&mut self) {
        while !self.step() {
            if self.looping {
                break;
            }
        }
    }
}

fn generator(input: &str) -> Simulation {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| (Point(x as i32, y as i32), c))
        })
        .fold(Simulation::default(), |mut acc, (point, c)| {
            if c == '^' {
                acc.position = point;
            }

            acc.cells.insert(point, Cell::from(c));
            acc
        })
}

fn solve(input: &Simulation) -> (usize, usize) {
    let mut original = input.clone();
    original.run();

    let visited_positions: HashSet<Point> =
        original.visited.iter().map(|&(point, _)| point).collect();
    let p1 = visited_positions.len();

    let p2 = visited_positions
        .par_iter()
        .filter(|&&point| {
            point != input.position && {
                let mut simulation = input.clone();
                simulation.cells.insert(point, Cell::Obstruction);
                simulation.run();
                simulation.looping
            }
        })
        .count();

    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

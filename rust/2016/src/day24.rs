use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Wall,
    Goal(u8),
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Wall,
            '.' => Cell::Empty,
            c if c.is_ascii_digit() => Cell::Goal(c as u8 - b'0'),
            _ => panic!("Invalid cell: {}", c),
        }
    }
}

type Point = (usize, usize);
type Map = HashMap<Point, Cell>;

fn generator(input: &str) -> Map {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().map(move |(x, c)| {
                let cell = Cell::from(c);
                let point = (x, y);
                (point, cell)
            })
        })
        .collect()
}

fn find_goal(map: &Map, goal: u8) -> Option<Point> {
    map.iter().find_map(|(point, cell)| {
        if cell == &Cell::Goal(goal) {
            Some(*point)
        } else {
            None
        }
    })
}

fn distance(map: &Map, start: Point, end: Point) -> usize {
    let mut search = VecDeque::from_iter([(start, 0)]);
    let mut visited = HashSet::new();
    while let Some((point, steps)) = search.pop_front() {
        if point == end {
            return steps;
        }

        if !visited.insert(point) {
            continue;
        }

        let (x, y) = point;
        for (dx, dy) in &[(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let new_point = (x.saturating_add_signed(*dx), y.saturating_add_signed(*dy));
            if let Some(cell) = map.get(&new_point)
                && *cell != Cell::Wall
            {
                search.push_back((new_point, steps + 1));
            }
        }
    }

    unreachable!()
}

fn solve(map: &Map) -> Option<(usize, usize)> {
    let start = find_goal(map, 0)?;
    let mut pois = vec![start];
    for (point, cell) in map {
        if *point != start && matches!(cell, Cell::Goal(_)) {
            pois.push(*point);
        }
    }

    let n = pois.len();
    let mut dist = vec![vec![0; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            let d = distance(map, pois[i], pois[j]);
            dist[i][j] = d;
            dist[j][i] = d;
        }
    }

    let mut min_open = usize::MAX;
    let mut min_return = usize::MAX;

    for perm in (1..n).permutations(n - 1) {
        let mut steps = 0;
        let mut prev = 0;
        for next in perm {
            steps += dist[prev][next];
            prev = next;
        }
        min_open = min_open.min(steps);
        min_return = min_return.min(steps + dist[prev][0]);
    }

    Some((min_open, min_return))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data).ok_or_else(|| anyhow::anyhow!("no solution"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

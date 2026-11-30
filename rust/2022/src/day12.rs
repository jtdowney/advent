use std::collections::{HashMap, HashSet, VecDeque};

type Point = (i32, i32);

#[derive(Clone, Debug, Default)]
struct Grid {
    start: Point,
    end: Point,
    map: HashMap<Point, u8>,
}

fn generator(input: &str) -> Grid {
    input
        .lines()
        .enumerate()
        .fold(Grid::default(), |mut grid, (y, line)| {
            for (x, b) in line.bytes().enumerate() {
                let point = (x as i32, y as i32);

                if b == b'S' {
                    grid.start = point;
                } else if b == b'E' {
                    grid.end = point;
                }

                let b = match b {
                    b'S' => b'a',
                    b'E' => b'z',
                    b => b,
                };

                grid.map.insert(point, b);
            }

            grid
        })
}

fn solve(grid: &Grid) -> (Option<usize>, Option<usize>) {
    let mut visited = HashSet::new();
    visited.insert(grid.end);

    let mut search = VecDeque::new();
    search.push_back((grid.end, 0));

    let mut p1 = None;
    let mut p2 = None;

    while let Some((current @ (x, y), steps)) = search.pop_front() {
        if current == grid.start && p1.is_none() {
            p1 = Some(steps);
        }
        if grid.map[&current] == b'a' && p2.is_none() {
            p2 = Some(steps);
        }
        if p1.is_some() && p2.is_some() {
            break;
        }

        let current_elev = grid.map[&current];
        for (dx, dy) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let neighbor = (x + dx, y + dy);
            if visited.contains(&neighbor) {
                continue;
            }
            if let Some(&neighbor_elev) = grid.map.get(&neighbor)
                && neighbor_elev + 1 >= current_elev
            {
                visited.insert(neighbor);
                search.push_back((neighbor, steps + 1));
            }
        }
    }

    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data);
    let p1 = p1.ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    let p2 = p2.ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

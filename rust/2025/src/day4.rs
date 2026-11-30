use std::collections::HashSet;

type Point = (i16, i16);

fn neighbors((x, y): Point, grid: &HashSet<Point>) -> impl Iterator<Item = Point> + '_ {
    [
        (x - 1, y - 1),
        (x, y - 1),
        (x + 1, y - 1),
        (x - 1, y),
        (x + 1, y),
        (x - 1, y + 1),
        (x, y + 1),
        (x + 1, y + 1),
    ]
    .into_iter()
    .filter(move |&p| grid.contains(&p))
}

fn is_removable(point: Point, grid: &HashSet<Point>) -> bool {
    neighbors(point, grid).count() < 4
}

fn generator(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| {
                #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
                if c == '@' {
                    Some((x as i16, y as i16))
                } else {
                    None
                }
            })
        })
        .collect()
}

fn solve(input: &HashSet<Point>) -> (usize, usize) {
    let mut grid = input.clone();
    let mut p1 = None;

    loop {
        let mut next = grid.clone();
        next.retain(|&p| !is_removable(p, &grid));
        let removed = grid.len() - next.len();

        if p1.is_none() {
            p1 = Some(removed);
        }

        if removed == 0 {
            break;
        }

        grid = next;
    }

    (p1.unwrap_or(0), input.len() - grid.len())
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

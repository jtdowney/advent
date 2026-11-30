use std::iter;

#[derive(Clone, Debug)]
struct Row {
    tiles: Vec<bool>,
}

impl Row {
    fn next(&self) -> Row {
        let tiles = (0..self.tiles.len())
            .map(|i| {
                let left = if i == 0 { false } else { self.tiles[i - 1] };
                let right = self.tiles.get(i + 1).copied().unwrap_or(false);

                (left && !right) || (!left && right)
            })
            .collect();

        Row { tiles }
    }
}

fn generator(input: &str) -> Row {
    let tiles = input.chars().map(|c| c == '^').collect();
    Row { tiles }
}

fn solve(input: &Row) -> (usize, usize) {
    const P1_ROWS: usize = 40;
    const P2_ROWS: usize = 400_000;

    let mut p1 = 0;
    let mut p2 = 0;

    for (idx, row) in iter::successors(Some(input.clone()), |row| Some(row.next()))
        .take(P2_ROWS)
        .enumerate()
    {
        p2 += row.tiles.iter().filter(|&&b| !b).count();
        if idx + 1 == P1_ROWS {
            p1 = p2;
        }
    }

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

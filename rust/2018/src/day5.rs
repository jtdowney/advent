trait PolymerUnit {
    fn is_reacting(&self, other: Self) -> bool;
}

impl PolymerUnit for char {
    fn is_reacting(&self, other: Self) -> bool {
        if self.is_ascii_uppercase() {
            self.to_ascii_lowercase() == other
        } else {
            self.to_ascii_uppercase() == other
        }
    }
}

fn fully_react(input: &[char]) -> Vec<char> {
    let mut polymers = input.to_vec();
    'outer: loop {
        for i in 0..polymers.len() {
            let current = polymers[i];
            if let Some(&next) = polymers.get(i + 1)
                && current.is_reacting(next)
            {
                let _ = polymers.drain(i..=i + 1);
                continue 'outer;
            }
        }

        break;
    }

    polymers
}

fn solve(input: &str) -> anyhow::Result<(usize, usize)> {
    let polymers = input.chars().collect::<Vec<_>>();
    let reacted = fully_react(&polymers);
    let p1 = reacted.len();
    let p2 = ('a'..='z')
        .map(|c| {
            reacted
                .iter()
                .copied()
                .filter(|u| !c.eq_ignore_ascii_case(u))
                .collect::<Vec<_>>()
        })
        .map(|polymers| fully_react(&polymers).len())
        .min()
        .ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;

    Ok((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(&input)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

use std::collections::{HashMap, VecDeque};

use anyhow::anyhow;

fn generator(input: &str) -> anyhow::Result<(usize, usize)> {
    let mut parts = input.split_whitespace();
    let players = parts
        .next()
        .and_then(|p| p.parse::<usize>().ok())
        .ok_or_else(|| anyhow!("Invalid players"))?;
    let marbles = parts
        .nth(5)
        .and_then(|p| p.parse::<usize>().ok())
        .ok_or_else(|| anyhow!("Invalid marbles"))?;

    Ok((players, marbles))
}

fn solve(&(players, marbles): &(usize, usize)) -> anyhow::Result<(usize, usize)> {
    let total_marbles = marbles * 100;
    let mut scores: HashMap<usize, usize> = HashMap::new();
    let mut circle = VecDeque::with_capacity(total_marbles);
    circle.push_front(0);
    let mut p1 = None;

    for (marble, player) in (1..=total_marbles).zip((1..=players).cycle()) {
        if marble % 23 == 0 {
            let mut tail = circle.split_off(circle.len() - 7);
            let scored = tail.pop_front().unwrap();

            for &item in tail.iter().rev() {
                circle.push_front(item);
            }

            *scores.entry(player).or_default() += marble + scored;
        } else {
            for _ in 0..2 {
                let current = circle.pop_front().unwrap();
                circle.push_back(current);
            }

            circle.push_front(marble);
        }

        if marble == marbles {
            p1 = scores.values().copied().max();
        }
    }

    let p1 = p1.ok_or_else(|| anyhow!("no solution for part 1"))?;
    let p2 = scores
        .into_values()
        .max()
        .ok_or_else(|| anyhow!("no solution for part 2"))?;
    Ok((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

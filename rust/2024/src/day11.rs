use std::{collections::HashMap, num::ParseIntError};

fn generator(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input.split_ascii_whitespace().map(str::parse).collect()
}

fn split_stone(stone: u64) -> (u64, u64) {
    let stone = stone.to_string();
    let half = stone.len() / 2;
    let (left, right) = stone.split_at(half);
    (left.parse().unwrap(), right.parse().unwrap())
}

fn count_stones(stones: &[u64], steps: usize, cache: &mut HashMap<(u64, usize), usize>) -> usize {
    if steps == 0 {
        return stones.len();
    }

    stones
        .iter()
        .map(|&stone| {
            if let Some(&value) = cache.get(&(stone, steps)) {
                value
            } else {
                let value = match stone {
                    0 => count_stones(&[1], steps - 1, cache),
                    s if s.to_string().len() % 2 == 0 => {
                        let (left, right) = split_stone(stone);
                        count_stones(&[left, right], steps - 1, cache)
                    }
                    s => count_stones(&[s * 2024], steps - 1, cache),
                };
                cache.insert((stone, steps), value);
                value
            }
        })
        .sum()
}

fn solve(input: &[u64]) -> (usize, usize) {
    let mut cache = HashMap::new();
    let p1 = count_stones(input, 25, &mut cache);
    let p2 = count_stones(input, 75, &mut cache);
    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

use std::{collections::HashMap, num::ParseIntError};

fn generator(input: &str) -> Result<Vec<u32>, ParseIntError> {
    input.split_whitespace().map(|line| line.parse()).collect()
}

fn rebalance(banks: &mut [u32]) {
    let banks_len = banks.len();
    let (max_index, _) =
        banks
            .iter()
            .enumerate()
            .fold((0, 0), |(max_index, max_value), (index, &value)| {
                if value > max_value {
                    (index, value)
                } else {
                    (max_index, max_value)
                }
            });
    let mut blocks = banks[max_index];
    banks[max_index] = 0;

    let mut index = max_index + 1;
    while blocks > 0 {
        banks[index % banks_len] += 1;
        blocks -= 1;
        index += 1;
    }
}

fn solve(input: &[u32]) -> Option<(usize, usize)> {
    let mut banks = input.to_vec();
    let mut seen = HashMap::new();
    (1..).find_map(|step| {
        rebalance(&mut banks);
        seen.insert(banks.clone(), step)
            .map(|first_seen| (step, step - first_seen))
    })
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data).ok_or_else(|| anyhow::anyhow!("no solution"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

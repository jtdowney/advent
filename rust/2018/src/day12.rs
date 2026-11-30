use std::collections::{HashMap, HashSet};

use anyhow::Context;

#[derive(Debug)]
struct Input {
    initial_state: HashSet<isize>,
    rules: HashMap<String, bool>,
}

fn generator(input: &str) -> anyhow::Result<Input> {
    let mut lines = input.lines();
    let initial_state = lines
        .next()
        .and_then(|line| {
            let mut parts = line.split(": ");
            let initial_state = parts.nth(1)?;
            Some(
                initial_state
                    .chars()
                    .enumerate()
                    .filter(|&(_, c)| c == '#')
                    .map(|(i, _)| i as isize)
                    .collect(),
            )
        })
        .context("unable to get initial state")?;

    let _ = lines.next();
    let rules = lines
        .map(|line| {
            let mut parts = line.split(" => ");
            let matches = parts.next()?.into();
            let next = parts.next().and_then(|s| s.chars().next())?;
            Some((matches, next == '#'))
        })
        .collect::<Option<HashMap<String, bool>>>()
        .context("unable to get rules")?;

    Ok(Input {
        initial_state,
        rules,
    })
}

fn next_generation(state: &HashSet<isize>, rules: &HashMap<String, bool>) -> HashSet<isize> {
    let mut next_state = HashSet::new();
    let min = state.iter().min().unwrap();
    let max = state.iter().max().unwrap();
    for i in min - 2..=max + 2 {
        let mut matches = String::new();
        for j in i - 2..=i + 2 {
            matches.push(if state.contains(&j) { '#' } else { '.' });
        }
        if let Some(&b) = rules.get(&matches)
            && b
        {
            next_state.insert(i);
        }
    }

    next_state
}

fn solve(input: &Input) -> anyhow::Result<(isize, isize)> {
    let mut state = input.initial_state.clone();
    let mut last_growth = 0;
    let mut last_sum = 0;
    let mut p1 = None;
    let mut p2 = None;

    for generation in 1isize.. {
        state = next_generation(&state, &input.rules);
        let sum = state.iter().sum::<isize>();

        if generation == 20 {
            p1 = Some(sum);
        }

        if p2.is_none() {
            let growth = sum - last_sum;
            if last_growth == growth {
                if generation == 1 {
                    return Err(anyhow::anyhow!("no solution for part 2"));
                }
                let rest = (50_000_000_000isize - (generation - 1)) * growth;
                p2 = Some(last_sum + rest);
            } else {
                last_growth = growth;
                last_sum = sum;
            }
        }

        if let (Some(p1_val), Some(p2_val)) = (p1, p2) {
            return Ok((p1_val, p2_val));
        }
    }

    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

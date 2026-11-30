use std::collections::{HashMap, HashSet};

fn generator(input: &str) -> HashMap<String, Vec<String>> {
    input.lines().filter_map(|line| line.split_once("-")).fold(
        HashMap::new(),
        |mut acc, (start, end)| {
            acc.entry(start.to_string())
                .or_default()
                .push(end.to_string());
            acc.entry(end.to_string())
                .or_default()
                .push(start.to_string());
            acc
        },
    )
}

#[derive(Default, Clone)]
struct SearchEntry<'a> {
    cave: &'a str,
    visited: HashSet<&'a str>,
    double_visited: bool,
}

fn is_small_cave(input: &str) -> bool {
    match input {
        "start" | "end" => false,
        value => value == value.to_ascii_lowercase(),
    }
}

fn solve(input: &HashMap<String, Vec<String>>) -> (usize, usize) {
    let mut p1 = 0;
    let mut p2 = 0;
    let mut search = vec![SearchEntry {
        cave: "start",
        double_visited: false,
        ..Default::default()
    }];

    while let Some(mut entry) = search.pop() {
        match (
            entry.cave,
            is_small_cave(entry.cave),
            entry.double_visited,
            entry.visited.contains(entry.cave),
        ) {
            ("end", _, _, _) => {
                if !entry.double_visited {
                    p1 += 1;
                }
                p2 += 1;
                continue;
            }
            (_, true, true, true) => continue,
            _ => {
                let double_visited = entry.double_visited
                    || (is_small_cave(entry.cave) && entry.visited.contains(entry.cave));
                entry.visited.insert(entry.cave);

                let neighbors = input[entry.cave]
                    .iter()
                    .filter(|&neighbor| neighbor != "start")
                    .map(|neighbor| SearchEntry {
                        cave: neighbor,
                        double_visited,
                        ..entry.clone()
                    });

                search.extend(neighbors);
            }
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

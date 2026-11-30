use std::collections::HashSet;

use anyhow::Context;

type Component = (u32, u32);

#[derive(Clone, Debug, Default)]
struct Bridge {
    components: Vec<Component>,
    port: u32,
    strength: u32,
}

impl Bridge {
    fn is_compatible(&self, (a, b): Component) -> bool {
        a == self.port || b == self.port
    }
}

fn generator(input: &str) -> anyhow::Result<HashSet<Component>> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split('/');
            let a = parts.next().context("unable to get part")?.parse::<u32>()?;
            let b = parts.next().context("unable to get part")?.parse::<u32>()?;
            Ok((a, b))
        })
        .collect()
}

struct State {
    components: HashSet<Component>,
    bridge: Bridge,
}

fn solve(input: &HashSet<Component>) -> (u32, u32) {
    let mut search = vec![State {
        components: input.clone(),
        bridge: Bridge::default(),
    }];

    let mut max_strength = 0;
    let mut longest = (0usize, 0u32);

    while let Some(current) = search.pop() {
        max_strength = max_strength.max(current.bridge.strength);
        let cand = (current.bridge.components.len(), current.bridge.strength);
        if cand > longest {
            longest = cand;
        }

        let next_components = current
            .components
            .iter()
            .filter(|&c| current.bridge.is_compatible(*c));
        for &component in next_components {
            let (a, b) = component;
            let mut next_bridge = current.bridge.clone();
            next_bridge.components.push(component);
            next_bridge.port = if a == next_bridge.port { b } else { a };
            next_bridge.strength += a + b;

            let mut next_components = current.components.clone();
            next_components.remove(&component);

            search.push(State {
                components: next_components,
                bridge: next_bridge,
            });
        }
    }

    (max_strength, longest.1)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

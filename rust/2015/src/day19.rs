use std::collections::HashSet;

struct Replacement {
    from: String,
    to: String,
}

struct Input {
    replacements: Vec<Replacement>,
    start: String,
}

fn generator(input: &str) -> Input {
    let parts = input.split("\n\n").collect::<Vec<_>>();
    let replacements = parts[0]
        .lines()
        .map(|line| {
            let parts = line.split(" => ").collect::<Vec<_>>();
            Replacement {
                from: parts[0].to_string(),
                to: parts[1].to_string(),
            }
        })
        .collect::<Vec<_>>();
    let start = parts[1].to_string();

    Input {
        replacements,
        start,
    }
}

fn part1(input: &Input) -> usize {
    let mut molecules = HashSet::new();
    for replacement in &input.replacements {
        for (i, _) in input.start.match_indices(&replacement.from) {
            let mut molecule = input.start.clone();
            molecule.replace_range(i..i + replacement.from.len(), &replacement.to);
            molecules.insert(molecule);
        }
    }

    molecules.len()
}

fn part2(input: &Input) -> usize {
    let mut steps = 0;
    let mut molecule = input.start.clone();
    while molecule != "e" {
        for replacement in &input.replacements {
            if let Some(i) = molecule.find(&replacement.to) {
                molecule.replace_range(i..i + replacement.to.len(), &replacement.from);
                steps += 1;
                break;
            }
        }
    }

    steps
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

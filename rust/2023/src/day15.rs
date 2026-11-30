use std::collections::HashMap;

fn generator(input: &str) -> Vec<String> {
    input.split(',').map(String::from).collect()
}

fn hash(input: &str) -> u8 {
    input.bytes().fold(0, |acc, value| {
        let next = (u32::from(acc) + u32::from(value)) * 17;
        (next % 256) as u8
    })
}

fn part1(input: &[String]) -> u32 {
    input.iter().map(|s| u32::from(hash(s))).sum()
}

fn part2(input: &[String]) -> u32 {
    let mut boxes = HashMap::<u8, Vec<(&str, u32)>>::new();
    for item in input {
        if let Some((label, focal)) = item.split_once('=') {
            let focal = focal.parse::<u32>().expect("number");
            let key = hash(label);

            let lenses = boxes.entry(key).or_default();
            if let Some(i) = lenses.iter().position(|&(l, _)| l == label) {
                lenses[i] = (label, focal);
            } else {
                lenses.push((label, focal));
            }
        } else {
            let label = item.trim_end_matches('-');
            let key = hash(label);

            let lenses = boxes.entry(key).or_default();
            if let Some(i) = lenses.iter().position(|&(l, _)| l == label) {
                lenses.remove(i);
            }
        }
    }

    boxes
        .iter()
        .map(|(id, slots)| {
            slots
                .iter()
                .enumerate()
                .map(|(slot, &(_, focal))| (u32::from(*id) + 1) * (slot as u32 + 1) * focal)
                .sum::<u32>()
        })
        .sum()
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

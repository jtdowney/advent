use std::iter;

use anyhow::Context;

fn generate(input: &str) -> anyhow::Result<Vec<i32>> {
    input
        .lines()
        .map(|line| line.parse::<i32>().context("parse number"))
        .collect()
}

fn calculate_fuel(mass: i32) -> i32 {
    (mass / 3) - 2
}

fn part1(input: &[i32]) -> i32 {
    input.iter().map(|&mass| calculate_fuel(mass)).sum()
}

fn part2(input: &[i32]) -> i32 {
    input
        .iter()
        .map(|&mass| {
            let fuel = calculate_fuel(mass);
            iter::successors(Some(fuel), |&prev_mass| {
                let fuel = calculate_fuel(prev_mass);
                Some(fuel)
            })
            .take_while(|fuel| fuel.is_positive())
            .sum::<i32>()
        })
        .sum()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generate(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

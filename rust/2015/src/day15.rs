use std::collections::HashMap;

use anyhow::bail;
use itertools::iproduct;
use nom::{
    Finish, IResult, Parser,
    bytes::complete::tag,
    character::complete::{alpha1, i16},
    combinator::map,
    multi::separated_list1,
    sequence::separated_pair,
};

type Ingrediants = HashMap<String, HashMap<String, isize>>;

fn properties(input: &str) -> IResult<&str, HashMap<String, isize>> {
    let (input, list) = separated_list1(
        tag(", "),
        separated_pair(map(alpha1, str::to_string), tag(" "), map(i16, isize::from)),
    )
    .parse(input)?;

    Ok((input, list.into_iter().collect()))
}

fn ingrediant(input: &str) -> IResult<&str, (String, HashMap<String, isize>)> {
    let (input, name) = map(alpha1, str::to_string).parse(input)?;
    let (input, _) = tag(": ").parse(input)?;
    let (input, properties) = properties(input)?;
    Ok((input, (name, properties)))
}

fn generator(input: &str) -> anyhow::Result<Ingrediants> {
    input.lines().try_fold(Ingrediants::new(), |mut acc, line| {
        match ingrediant(line).finish() {
            Ok((_, (key, value))) => acc.insert(key, value),
            Err(e) => bail!("failed to parse {line}: {e}"),
        };

        Ok(acc)
    })
}

fn solve(input: &Ingrediants) -> (isize, isize) {
    iproduct!(0..=100, 0..=100, 0..=100, 0..=100)
        .filter(|(a, b, c, d)| a + b + c + d == 100)
        .fold(
            (0, 0),
            |(best_all, best_500), (sprinkles, butterscotch, chocolate, candy)| {
                let amounts = [
                    ("Sprinkles", sprinkles),
                    ("Butterscotch", butterscotch),
                    ("Chocolate", chocolate),
                    ("Candy", candy),
                ];

                let score = ["capacity", "durability", "flavor", "texture"]
                    .iter()
                    .map(|prop| {
                        amounts
                            .iter()
                            .map(|(name, value)| input[*name][*prop] * value)
                            .sum::<isize>()
                            .max(0)
                    })
                    .product::<isize>();

                let calories = amounts
                    .iter()
                    .map(|(name, value)| input[*name]["calories"] * value)
                    .sum::<isize>();

                let best_all = best_all.max(score);
                let best_500 = if calories == 500 {
                    best_500.max(score)
                } else {
                    best_500
                };

                (best_all, best_500)
            },
        )
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

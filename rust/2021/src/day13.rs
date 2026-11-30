use std::{collections::HashSet, fmt::Write};

use anyhow::{Context, bail};

type Point = (i16, i16);
type Paper = HashSet<Point>;

#[derive(Debug, Clone, Copy)]
enum Fold {
    Up(i16),
    Left(i16),
}

#[derive(Debug)]
struct Input {
    paper: Paper,
    folds: Vec<Fold>,
}

fn generator(input: &str) -> anyhow::Result<Input> {
    let paper = input
        .lines()
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let (x, y) = line.split_once(',').context("unable to split point")?;
            let x = x.parse()?;
            let y = y.parse()?;

            Ok((x, y))
        })
        .collect::<anyhow::Result<Paper>>()?;

    let folds = input
        .lines()
        .skip(paper.len() + 1)
        .map(|line| {
            let (instruction, position) = line.split_once('=').context("unable to split fold")?;
            let position = position.parse()?;

            let fold = match instruction {
                "fold along x" => Fold::Left(position),
                "fold along y" => Fold::Up(position),
                _ => bail!("bad fold"),
            };

            Ok(fold)
        })
        .collect::<anyhow::Result<Vec<Fold>>>()?;

    Ok(Input { paper, folds })
}

fn folds(input: &Input) -> impl Iterator<Item = Paper> + '_ {
    input
        .folds
        .iter()
        .scan(input.paper.clone(), |paper, &fold| {
            let next = paper
                .iter()
                .map(|&(x, y)| match fold {
                    Fold::Left(fx) if fx < x => (-(x - fx - fx), y),
                    Fold::Up(fy) if fy < y => (x, -(y - fy - fy)),
                    _ => (x, y),
                })
                .collect::<Paper>();

            *paper = next.clone();
            Some(next)
        })
}

fn solve(input: &Input) -> anyhow::Result<(usize, String)> {
    let mut stream = folds(input);
    let first = stream.next().context("unable to find solution")?;
    let p1 = first.len();
    let paper = stream.last().unwrap_or(first);

    let &(maxx, _) = paper
        .iter()
        .max_by_key(|(x, _)| x)
        .context("unable to find max x")?;
    let &(_, maxy) = paper
        .iter()
        .max_by_key(|(_, y)| y)
        .context("unable to find max y")?;

    let mut buffer = String::new();
    writeln!(buffer)?;
    for y in 0..=maxy {
        for x in 0..=maxx {
            if paper.contains(&(x, y)) {
                write!(buffer, "#")?;
            } else {
                write!(buffer, ".")?;
            }
        }

        writeln!(buffer)?;
    }

    Ok((p1, buffer))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data)?;
    println!("Part 1: {p1}");
    println!("Part 2:{p2}");
    Ok(())
}

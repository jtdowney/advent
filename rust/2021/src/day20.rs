use std::{collections::HashMap, iter};

use anyhow::Context;
use itertools::{Itertools, iproduct};

type Point = (i16, i16);

#[derive(Clone, Debug)]
struct Image {
    pixels: HashMap<Point, bool>,
    space_pixel: bool,
}

fn enhance(image: Image, enhancement: &[bool]) -> impl Iterator<Item = Image> + '_ {
    iter::successors(Some(image), |previous| {
        let (&(startx, _), &(endx, _)) = previous
            .pixels
            .keys()
            .minmax_by_key(|(x, _)| x)
            .into_option()?;
        let (&(_, starty), &(_, endy)) = previous
            .pixels
            .keys()
            .minmax_by_key(|(_, y)| y)
            .into_option()?;

        let pixels = iproduct!((startx - 1)..=(endx + 1), (starty - 1)..=(endy + 1))
            .map(|(x, y)| {
                let lookup = [
                    (-1, -1),
                    (0, -1),
                    (1, -1),
                    (-1, 0),
                    (0, 0),
                    (1, 0),
                    (-1, 1),
                    (0, 1),
                    (1, 1),
                ]
                .into_iter()
                .map(move |(dx, dy)| (x + dx, y + dy))
                .fold(0, |acc, point| {
                    let bit = previous
                        .pixels
                        .get(&point)
                        .copied()
                        .unwrap_or(previous.space_pixel) as usize;
                    (acc << 1) + bit
                });

                let value = enhancement[lookup];
                ((x, y), value)
            })
            .collect();

        let space_pixel = if previous.space_pixel {
            enhancement.last().copied().unwrap_or_default()
        } else {
            enhancement.first().copied().unwrap_or_default()
        };

        let image = Image {
            pixels,
            space_pixel,
        };

        Some(image)
    })
    .skip(1)
}

#[derive(Debug)]
struct Input {
    enhancement: Vec<bool>,
    image: Image,
}

fn parse_pixel(pixel: char) -> bool {
    match pixel {
        '#' => true,
        '.' => false,
        c => panic!("unrecognizable value {}", c),
    }
}

fn generator(input: &str) -> anyhow::Result<Input> {
    let mut lines = input.lines();
    let enhancement = lines
        .next()
        .map(|line| line.chars().map(parse_pixel).collect())
        .context("unable to read enhancement")?;

    let pixels = lines
        .skip(1)
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().map(move |(x, c)| {
                let value = parse_pixel(c);
                ((x as i16, y as i16), value)
            })
        })
        .collect();
    let image = Image {
        pixels,
        space_pixel: false,
    };

    Ok(Input { enhancement, image })
}

fn lit_pixels(image: &Image) -> usize {
    image.pixels.values().filter(|&&v| v).count()
}

fn solve(input: &Input) -> Option<(usize, usize)> {
    let mut steps = enhance(input.image.clone(), &input.enhancement);
    let p1 = lit_pixels(&steps.nth(1)?);
    let p2 = lit_pixels(&steps.nth(47)?);

    Some((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data).ok_or_else(|| anyhow::anyhow!("no solution"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

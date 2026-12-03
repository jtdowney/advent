use std::collections::HashSet;

use anyhow::bail;
use itertools::Itertools;

type Point = (i16, i16);

fn generator(input: &str) -> anyhow::Result<HashSet<Point>> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.char_indices().map(move |(x, c)| match c {
                '#' => Ok(Some((x as i16, y as i16))),
                '.' => Ok(None),
                _ => bail!("Invalid character: {}", c),
            })
        })
        .filter_map(Result::transpose)
        .collect()
}

fn part1(input: &HashSet<Point>) -> usize {
    (0..input.len() as i16)
        .map(|y1| {
            let row_incicies = input
                .iter()
                .filter_map(move |&(x, py)| if py == y1 { Some(x) } else { None });
            row_incicies
                .array_combinations()
                .filter(|&[x1, x2]| {
                    let distance = (x1 - x2).abs();
                    let y2 = y1 + distance;
                    input.contains(&(x1, y2)) && input.contains(&(x2, y2))
                })
                .count()
        })
        .sum()
}

fn part2(input: &HashSet<Point>) -> usize {
    input
        .iter()
        .cartesian_product(input.iter())
        .filter(|&(&(ax, ay), &(bx, by))| {
            let dx = bx - ax;
            let dy = by - ay;
            dx > 0
                && dy >= 0
                && input.contains(&(ax - dy, ay + dx))
                && input.contains(&(bx - dy, by + dx))
        })
        .count()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_1: &str = "\
#...#
.....
.....
.....
#...#";

    const SAMPLE_2: &str = "\
.#..#
.....
.....
.#..#
.....";

    const SAMPLE_3: &str = "\
.....
.....
.##..
.##..
.....";

    const SAMPLE_4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";

    const SAMPLE_5: &str = "\
#..#
.##.
.##.
#..#";

    const SAMPLE_6: &str = "\
#...#
.....
..#.#
.....
#.#.#";

    const SAMPLE_7: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const SAMPLE_8: &str = "\
.##..
.##.#
.....
#.##.
..##.";

    const SAMPLE_9: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

    const SAMPLE_10: &str = "\
#####
#####
#####
#####
#####";

    const DIAMOND: &str = "\
.#.
#.#
.#.";

    const TILTED: &str = "\
.#..
...#
#...
..#.";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(SAMPLE_1).unwrap()), 1);
        assert_eq!(part1(&generator(SAMPLE_2).unwrap()), 1);
        assert_eq!(part1(&generator(SAMPLE_3).unwrap()), 1);
        assert_eq!(part1(&generator(SAMPLE_4).unwrap()), 1);
        assert_eq!(part1(&generator(SAMPLE_5).unwrap()), 2);
        assert_eq!(part1(&generator(SAMPLE_6).unwrap()), 2);
        assert_eq!(part1(&generator(SAMPLE_7).unwrap()), 2);
        assert_eq!(part1(&generator(SAMPLE_8).unwrap()), 2);
        assert_eq!(part1(&generator(SAMPLE_9).unwrap()), 5);
        assert_eq!(part1(&generator(SAMPLE_10).unwrap()), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(DIAMOND).unwrap()), 1);
        assert_eq!(part2(&generator(TILTED).unwrap()), 1);
        assert_eq!(part2(&generator(SAMPLE_10).unwrap()), 50);
    }
}

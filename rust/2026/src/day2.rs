use std::collections::hash_map::Entry;

use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(anyhow::anyhow!("Invalid waypoint character: {}", value)),
        }
    }
}

impl Waypoint {
    fn distance_to(self, target: Self) -> usize {
        let from = self as usize;
        let to = target as usize;
        if to > from { to - from } else { to + 6 - from }
    }
}

fn generator(input: &str) -> anyhow::Result<Vec<Waypoint>> {
    input.chars().map(Waypoint::try_from).collect()
}

fn part1(input: &[Waypoint]) -> usize {
    input
        .iter()
        .scan(Waypoint::Red, |pos, &target| {
            let dist = pos.distance_to(target);
            *pos = target;
            Some(dist)
        })
        .sum()
}

fn part2(input: &[Waypoint]) -> usize {
    let mut remaining = input.iter().copied().counts();
    let mut pos = Waypoint::Red;
    let mut distance = 0;

    while let Some(next) = remaining
        .keys()
        .copied()
        .max_by_key(|&target| pos.distance_to(target))
    {
        distance += pos.distance_to(next);
        if let Entry::Occupied(mut entry) = remaining.entry(next) {
            *entry.get_mut() -= 1;
            if *entry.get() == 0 {
                entry.remove();
            }
        }

        pos = next;
    }

    distance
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

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator("obbvb").unwrap()), 16);
        assert_eq!(part1(&generator("roygbv").unwrap()), 11);
        assert_eq!(part1(&generator("vbgyor").unwrap()), 30);
        assert_eq!(part1(&generator("vvvvvv").unwrap()), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator("rybryb").unwrap()), 32);
        assert_eq!(part2(&generator("vrvbvg").unwrap()), 33);
        assert_eq!(part2(&generator("groovyyoyo").unwrap()), 55);
        assert_eq!(part2(&generator("roygbvroygbvroygbv").unwrap()), 103);
    }
}

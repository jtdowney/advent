use std::cmp::Reverse;

use itertools::Itertools;

fn generator(input: &str) -> anyhow::Result<Vec<usize>> {
    input.lines().map(|line| Ok(line.parse()?)).collect()
}

fn part1(input: &[usize]) -> usize {
    input
        .iter()
        .copied()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| Reverse(count))
        .map(|(id, _)| id)
        .product()
}

fn part2(input: &[usize]) -> usize {
    input
        .iter()
        .copied()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id)
        .product()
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

    const SAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        let data = generator(SAMPLE).unwrap();
        assert_eq!(part1(&data), 186_276);
    }

    #[test]
    fn test_part2() {
        let data = generator(SAMPLE).unwrap();
        assert_eq!(part2(&data), 193_050);
    }
}

use std::{clone::Clone, ops::RangeInclusive};

use anyhow::Context;

fn is_repetition(bytes: &[u8], chunks: usize) -> bool {
    if !bytes.len().is_multiple_of(chunks) {
        return false;
    }

    let chunk_size = bytes.len() / chunks;
    let first = &bytes[..chunk_size];

    bytes.chunks(chunk_size).all(|chunk| chunk == first)
}

fn generator(input: &str) -> anyhow::Result<Vec<RangeInclusive<u64>>> {
    input
        .trim()
        .split(',')
        .map(|part| {
            let (min, max) = part.trim().split_once('-').context("missing range")?;
            let range = min.parse()?..=max.parse()?;
            anyhow::Ok(range)
        })
        .collect()
}

fn solve(input: &[RangeInclusive<u64>]) -> (u64, u64) {
    input
        .iter()
        .flat_map(Clone::clone)
        .fold((0, 0), |(p1, p2), id| {
            let id_str = id.to_string();
            let bytes = id_str.as_bytes();
            if is_repetition(bytes, 2) {
                (p1 + id, p2 + id)
            } else if (3..=bytes.len())
                .filter(|&size| bytes.len().is_multiple_of(size))
                .any(|chunks| is_repetition(bytes, chunks))
            {
                (p1, p2 + id)
            } else {
                (p1, p2)
            }
        })
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repeated_ids_part1() {
        assert!(is_repetition(b"55", 2));
        assert!(is_repetition(b"6464", 2));
        assert!(is_repetition(b"123123", 2));
        assert!(is_repetition(b"1188511885", 2));
        assert!(!is_repetition(b"101", 2));
    }

    #[test]
    fn test_repeated_ids_part2() {
        assert!(is_repetition(b"12341234", 2));
        assert!(is_repetition(b"123123123", 3));
        assert!(is_repetition(b"1212121212", 5));
        assert!(is_repetition(b"1111111", 7));
        assert!(!is_repetition(b"12345", 2));
        assert!(!is_repetition(b"123456", 3));
    }
}

use std::collections::HashSet;

use itertools::Itertools;

fn password_candidates(input: &str) -> impl Iterator<Item = String> + '_ {
    std::iter::successors(Some(input.to_string()), |previous| {
        let mut next = previous.bytes().rev().collect::<Vec<u8>>();
        let mut position = 0;
        loop {
            next[position] += 1;
            if next[position] > b'z' {
                next[position] = b'a';
                position += 1;
            } else {
                break;
            }
        }

        next.reverse();
        let password = String::from_utf8(next).unwrap();
        Some(password)
    })
}

fn is_valid_password(password: &str) -> bool {
    let pairs = password
        .bytes()
        .tuple_windows()
        .filter(|(a, b)| a == b)
        .collect::<HashSet<(u8, u8)>>();
    password
        .bytes()
        .tuple_windows()
        .any(|(a, b, c)| a + 1 == b && b + 1 == c)
        && !(password.contains('i') || password.contains('o') || password.contains('l'))
        && pairs.len() >= 2
}

fn solve(input: &str) -> anyhow::Result<(String, String)> {
    let mut valid = password_candidates(input)
        .skip(1)
        .filter(|p| is_valid_password(p));
    let p1 = valid
        .next()
        .ok_or_else(|| anyhow::anyhow!("no solution for part 1"))?;
    let p2 = valid
        .next()
        .ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    Ok((p1, p2))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(&input)?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forbidden_letters() {
        assert!(!is_valid_password("abclddff"));
        assert!(is_valid_password("abcuddee"));
    }

    #[test]
    fn part1_and_part2_differ() {
        let (p1, p2) = solve("abcdefgh").unwrap();
        assert_eq!(p1, "abcdffaa");
        assert_ne!(p1, p2);
        assert_eq!(p2, "abcdffbb");
    }
}

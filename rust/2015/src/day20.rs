use std::num::ParseIntError;

fn generator(input: &str) -> Result<usize, ParseIntError> {
    input.parse()
}

fn elves_visited(house: usize) -> Vec<usize> {
    let mut elves = vec![];
    let mut i = 1;
    while i * i <= house {
        if house.is_multiple_of(i) {
            elves.push(i);

            if i * i != house {
                elves.push(house / i);
            }
        }

        i += 1;
    }

    elves
}

fn solve(target: usize) -> (usize, usize) {
    let mut p1 = None;
    let mut p2 = None;

    for house in 1.. {
        let elves = elves_visited(house);
        if p1.is_none() {
            let presents: usize = elves.iter().map(|elf| elf * 10).sum();
            if presents >= target {
                p1 = Some(house);
            }
        }
        if p2.is_none() {
            let presents: usize = elves
                .iter()
                .filter(|&elf| house / elf <= 50)
                .map(|elf| elf * 11)
                .sum();
            if presents >= target {
                p2 = Some(house);
            }
        }
        if let (Some(h1), Some(h2)) = (p1, p2) {
            return (h1, h2);
        }
    }

    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

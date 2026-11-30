use itertools::Itertools;

fn generator(input: &str) -> Vec<String> {
    input.lines().map(|line| line.to_string()).collect()
}

fn part1(input: &[String]) -> usize {
    let (twos, threes) = input.iter().fold((0, 0), |(mut twos, mut threes), line| {
        let freqs = line.chars().counts();

        if freqs.values().any(|&n| n == 2) {
            twos += 1;
        }

        if freqs.values().any(|&n| n == 3) {
            threes += 1;
        }

        (twos, threes)
    });

    twos * threes
}

fn part2(input: &[String]) -> Option<String> {
    input
        .iter()
        .tuple_combinations()
        .find(|(item1, item2)| {
            let edits = item1
                .chars()
                .zip(item2.chars())
                .filter(|(c1, c2)| c1 != c2)
                .count();
            edits == 1
        })
        .map(|(item1, item2)| {
            item1
                .chars()
                .zip(item2.chars())
                .filter(|(c1, c2)| c1 == c2)
                .map(|(c, _)| c)
                .collect()
        })
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let p1 = part1(&data);
    let p2 = part2(&data).ok_or_else(|| anyhow::anyhow!("no solution for part 2"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

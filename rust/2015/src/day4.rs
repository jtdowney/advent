fn solve(input: &str) -> (usize, usize) {
    let mut p1 = None;
    for n in 1.. {
        let hash = format!("{:x}", md5::compute(format!("{input}{n}")));
        if p1.is_none() && hash.starts_with("00000") {
            p1 = Some(n);
        }
        if hash.starts_with("000000") {
            return (p1.unwrap(), n);
        }
    }
    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(&input);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

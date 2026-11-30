fn solve(input: &str) -> (String, String) {
    let mut p1 = String::with_capacity(8);
    let mut p2 = [None; 8];

    for n in 0.. {
        let hash = format!("{:x}", md5::compute(format!("{input}{n}")));
        if let Some(rest) = hash.strip_prefix("00000") {
            let mut chars = rest.chars();
            let c5 = chars.next().unwrap();
            let c6 = chars.next().unwrap();

            if p1.len() < 8 {
                p1.push(c5);
            }

            if let Some(index) = c5.to_digit(16).map(|d| d as usize)
                && index < 8
                && p2[index].is_none()
            {
                p2[index] = Some(c6);
            }

            if p1.len() == 8 && p2.iter().all(|c| c.is_some()) {
                let p2: String = p2.into_iter().map(Option::unwrap).collect();
                return (p1, p2);
            }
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

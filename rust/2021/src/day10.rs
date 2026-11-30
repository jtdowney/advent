fn generator(input: &str) -> Vec<String> {
    input.lines().map(String::from).collect()
}

fn check_syntax(line: &str) -> Result<Vec<char>, char> {
    line.chars().try_fold(vec![], |mut stack, c| {
        match (c, stack.last()) {
            ('(' | '[' | '{' | '<', _) => stack.push(c),
            (')', Some('(')) | (']', Some('[')) | ('}', Some('{')) | ('>', Some('<')) => {
                stack.pop();
            }
            _ => return Err(c),
        }

        Ok(stack)
    })
}

fn solve(input: &[String]) -> (u64, u64) {
    let mut p1 = 0;
    let mut scores = Vec::new();

    for line in input {
        match check_syntax(line) {
            Err(c) => {
                p1 += match c {
                    ')' => 3,
                    ']' => 57,
                    '}' => 1197,
                    '>' => 25137,
                    _ => unreachable!(),
                };
            }
            Ok(stack) => {
                let score = stack
                    .iter()
                    .rev()
                    .map(|&c| match c {
                        '(' => 1,
                        '[' => 2,
                        '{' => 3,
                        '<' => 4,
                        _ => unreachable!(),
                    })
                    .fold(0, |acc, score| acc * 5 + score);
                scores.push(score);
            }
        }
    }

    scores.sort_unstable();
    let p2 = scores[scores.len() / 2];

    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

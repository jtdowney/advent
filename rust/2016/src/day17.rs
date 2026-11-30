use std::collections::VecDeque;

type Point = (i8, i8);
const START_POSITION: Point = (0, 0);
const END_POSITION: Point = (3, 3);
const WIDTH: i8 = 3;
const HEIGHT: i8 = 3;

#[derive(Clone, Debug)]
struct Step {
    position: Point,
    path: String,
}

impl Step {
    fn next_steps<'a>(&'a self, input: &'a str) -> Vec<Step> {
        let mut context = md5::Context::new();
        context.consume(input);
        context.consume(&self.path);

        let (x, y) = self.position;
        let hash = format!("{:x}", context.finalize());
        hash.chars()
            .enumerate()
            .take(4)
            .filter(|(_, c)| ('b'..='f').contains(c))
            .map(move |(i, _)| {
                let position = match i {
                    0 => (x, y - 1),
                    1 => (x, y + 1),
                    2 => (x - 1, y),
                    3 => (x + 1, y),
                    _ => unreachable!(),
                };

                let path = match i {
                    0 => "U",
                    1 => "D",
                    2 => "L",
                    3 => "R",
                    _ => unreachable!(),
                };

                let mut step = self.clone();
                step.position = position;
                step.path.push_str(path);
                step
            })
            .filter(|step| {
                let (x, y) = step.position;
                x >= 0 && y >= 0 && x <= WIDTH && y <= HEIGHT
            })
            .collect()
    }
}

fn solve(input: &str) -> Option<(String, usize)> {
    let mut next_steps = VecDeque::from_iter([Step {
        position: START_POSITION,
        path: String::new(),
    }]);

    let mut p1 = None;
    let mut p2 = None;

    while let Some(step) = next_steps.pop_front() {
        if step.position == END_POSITION {
            if p1.is_none() {
                p1 = Some(step.path.clone());
            }
            p2 = Some(p2.map_or(step.path.len(), |max: usize| max.max(step.path.len())));
            continue;
        }

        for step in step.next_steps(input) {
            next_steps.push_back(step);
        }
    }

    Some((p1?, p2?))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(&input).ok_or_else(|| anyhow::anyhow!("no solution"))?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[derive(Debug, Default, Clone, Copy)]
struct State {
    score: usize,
    depth: usize,
    ignore: bool,
    garbage: bool,
}

fn part1(input: &str) -> usize {
    let state = input.chars().fold(State::default(), |mut state, c| {
        if state.ignore {
            state.ignore = false;
            return state;
        }

        if state.garbage && (c != '>' && c != '!') {
            return state;
        }

        match c {
            '{' => {
                state.depth += 1;
            }
            '}' => {
                state.score += state.depth;
                state.depth -= 1;
            }
            '<' => {
                state.garbage = true;
            }
            '>' => {
                state.garbage = false;
            }
            '!' => {
                state.ignore = true;
            }
            _ => {}
        };

        state
    });

    state.score
}

fn part2(input: &str) -> usize {
    let state = input.chars().fold(State::default(), |mut state, c| {
        if state.ignore {
            state.ignore = false;
            return state;
        }

        if state.garbage && (c != '>' && c != '!') {
            state.score += 1;
            return state;
        }

        match c {
            '<' => {
                state.garbage = true;
            }
            '>' => {
                state.garbage = false;
            }
            '!' => {
                state.ignore = true;
            }
            _ => {}
        };

        state
    });

    state.score
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let p1 = part1(&input);
    let p2 = part2(&input);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

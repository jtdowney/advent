use std::{collections::VecDeque, num::ParseIntError};

struct Scoreboard {
    position: usize,
    scores: Vec<char>,
    workers: (usize, usize),
}

impl Default for Scoreboard {
    fn default() -> Self {
        Scoreboard {
            position: 0,
            scores: vec!['3', '7'],
            workers: (0, 1),
        }
    }
}

impl Iterator for Scoreboard {
    type Item = char;

    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.scores.len() {
            let (left, right) = self.workers;
            let left_score = self.scores[left].to_digit(10).unwrap() as usize;
            let right_score = self.scores[right].to_digit(10).unwrap() as usize;
            let score = left_score + right_score;
            self.scores.extend(score.to_string().chars());

            let left = (left + left_score + 1) % self.scores.len();
            let right = (right + right_score + 1) % self.scores.len();

            self.workers = (left, right);
        }

        let item = self.scores.get(self.position).cloned();
        self.position += 1;

        item
    }
}

fn generator(input: &str) -> Result<usize, ParseIntError> {
    input.parse()
}

fn solve(input: &usize) -> (String, usize) {
    let input_chars = input.to_string().chars().collect::<Vec<char>>();
    let mut window = VecDeque::new();
    let mut p1 = String::with_capacity(10);
    let mut p2 = None;

    for (i, score) in Scoreboard::default().enumerate() {
        if i >= *input && p1.len() < 10 {
            p1.push(score);
        }

        if p2.is_none() {
            window.push_back(score);
            if window.len() > input_chars.len() {
                let _ = window.pop_front();
            }

            if window == input_chars {
                p2 = Some(i - input_chars.len() + 1);
            }
        }

        if p1.len() == 10
            && let Some(p2_val) = p2
        {
            return (p1, p2_val);
        }
    }

    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

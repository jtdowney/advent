use std::{collections::HashMap, str::FromStr};

const START: &str = ".#./..#/###";

#[derive(Clone, Eq, Hash, PartialEq)]
struct Pattern {
    pixels: Vec<Vec<bool>>,
}

impl FromStr for Pattern {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let pixels = s
            .split('/')
            .map(|row| row.chars().map(|c| c == '#').collect())
            .collect();

        Ok(Self { pixels })
    }
}

impl Pattern {
    fn rotate(&self) -> Self {
        let size = self.pixels.len();
        let pixels = (0..size)
            .map(|i| (0..size).rev().map(|j| self.pixels[j][i]).collect())
            .collect();

        Self { pixels }
    }

    fn flip(&self) -> Self {
        let end = self.pixels.len() - 1;
        let pixels = self
            .pixels
            .iter()
            .map(|row| {
                let mut row = row.clone();
                row.swap(0, end);
                row
            })
            .collect();

        Self { pixels }
    }
}

impl IntoIterator for Pattern {
    type Item = Self;
    type IntoIter = PatternIter;

    fn into_iter(self) -> Self::IntoIter {
        PatternIter {
            pattern: self,
            index: 0,
        }
    }
}

struct PatternIter {
    pattern: Pattern,
    index: usize,
}

impl Iterator for PatternIter {
    type Item = Pattern;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index == 8 {
            return None;
        }

        let current = self.pattern.clone();
        let mut next = self.pattern.rotate();
        if self.index == 3 {
            next = next.flip();
        }

        self.pattern = next;
        self.index += 1;

        Some(current)
    }
}

#[derive(Clone)]
struct Rule {
    input: Pattern,
    output: Pattern,
}

impl FromStr for Rule {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut patterns = s
            .split(" => ")
            .map(|p| p.parse())
            .collect::<Result<Vec<Pattern>, _>>()?;
        Ok(Self {
            input: patterns.remove(0),
            output: patterns.remove(0),
        })
    }
}

struct RuleBook(HashMap<Pattern, Pattern>);

impl FromIterator<Rule> for RuleBook {
    fn from_iter<I: IntoIterator<Item = Rule>>(iter: I) -> Self {
        let mut map = HashMap::new();
        for rule in iter {
            for pattern in rule.input {
                map.insert(pattern, rule.output.clone());
            }
        }

        Self(map)
    }
}

impl RuleBook {
    fn apply(&self, pattern: &Pattern) -> Pattern {
        self.0.get(pattern).unwrap().clone()
    }
}

struct Image {
    pixels: Vec<Vec<bool>>,
}

impl FromStr for Image {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let pixels = s
            .split('/')
            .map(|row| row.chars().map(|c| c == '#').collect())
            .collect();

        Ok(Self { pixels })
    }
}

impl Image {
    fn enhance(&self, rule_book: &RuleBook) -> Self {
        let patterns = self.subdivide();
        let mut new_patterns = vec![];
        for pattern in patterns {
            new_patterns.push(rule_book.apply(&pattern));
        }

        self.combine(&new_patterns)
    }

    fn subdivide(&self) -> Vec<Pattern> {
        let size = self.pixels.len();
        let mut patterns = vec![];
        if size.is_multiple_of(2) {
            for y in (0..size).step_by(2) {
                for x in (0..size).step_by(2) {
                    let mut pixels = vec![];
                    for i in 0..2 {
                        let mut row = vec![];
                        for j in 0..2 {
                            row.push(self.pixels[y + i][x + j]);
                        }

                        pixels.push(row);
                    }

                    patterns.push(Pattern { pixels });
                }
            }
        } else {
            for y in (0..size).step_by(3) {
                for x in (0..size).step_by(3) {
                    let mut pixels = vec![];
                    for i in 0..3 {
                        let mut row = vec![];
                        for j in 0..3 {
                            row.push(self.pixels[y + i][x + j]);
                        }

                        pixels.push(row);
                    }

                    patterns.push(Pattern { pixels });
                }
            }
        }

        patterns
    }

    fn combine(&self, patterns: &[Pattern]) -> Self {
        let size = (patterns.len() as f64).sqrt() as usize;
        let pattern_size = patterns[0].pixels.len();
        let new_size = size * pattern_size;
        let mut pixels = vec![vec![false; new_size]; new_size];
        for y in 0..size {
            for x in 0..size {
                let pattern = &patterns[y * size + x];
                for i in 0..pattern_size {
                    for j in 0..pattern_size {
                        pixels[y * pattern_size + i][x * pattern_size + j] = pattern.pixels[i][j];
                    }
                }
            }
        }

        Image { pixels }
    }

    fn count_ones(&self) -> usize {
        self.pixels
            .iter()
            .map(|row| row.iter().filter(|&&b| b).count())
            .sum()
    }
}

fn generator(input: &str) -> anyhow::Result<Vec<Rule>> {
    input.lines().map(|line| line.parse()).collect()
}

fn solve(input: &[Rule]) -> (usize, usize) {
    let rule_book = input.iter().cloned().collect::<RuleBook>();
    let mut image = START.parse::<Image>().unwrap();
    for _ in 0..5 {
        image = image.enhance(&rule_book);
    }
    let p1 = image.count_ones();

    for _ in 0..13 {
        image = image.enhance(&rule_book);
    }
    let p2 = image.count_ones();

    (p1, p2)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

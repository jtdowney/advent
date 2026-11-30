use std::{cmp::Ordering, collections::HashSet};

use anyhow::Context;
use num::integer::lcm;

type Vector = (i64, i64, i64);

#[derive(Copy, Clone)]
struct Moon {
    position: Vector,
    velocity: Vector,
}

impl Moon {
    fn potenial_energy(self) -> i64 {
        self.position.0.abs() + self.position.1.abs() + self.position.2.abs()
    }

    fn kinetic_energy(self) -> i64 {
        self.velocity.0.abs() + self.velocity.1.abs() + self.velocity.2.abs()
    }

    fn total_energy(self) -> i64 {
        self.potenial_energy() * self.kinetic_energy()
    }

    fn accelerate(&mut self, delta: Vector) {
        self.velocity.0 += delta.0;
        self.velocity.1 += delta.1;
        self.velocity.2 += delta.2;
    }

    fn update_position(&mut self) {
        self.position.0 += self.velocity.0;
        self.position.1 += self.velocity.1;
        self.position.2 += self.velocity.2;
    }
}

fn delta(a: i64, b: i64) -> i64 {
    match a.cmp(&b) {
        Ordering::Less => 1,
        Ordering::Greater => -1,
        Ordering::Equal => 0,
    }
}

fn calculate_accleration(moons: &mut [Moon], index: usize) {
    let length = moons.len();
    let delta = (0..length)
        .filter(|&j| j != index)
        .map(|j| {
            let (ax, ay, az) = moons[index].position;
            let (bx, by, bz) = moons[j].position;

            (delta(ax, bx), delta(ay, by), delta(az, bz))
        })
        .fold(Vector::default(), |(x, y, z), (dx, dy, dz)| {
            (x + dx, y + dy, z + dz)
        });

    moons[index].accelerate(delta);
}

fn generate(input: &str) -> anyhow::Result<Vec<Moon>> {
    input
        .lines()
        .map(|line| {
            let parts = line
                .trim_matches(['<', '>'].as_ref())
                .split(", ")
                .map(|part| {
                    part.split('=')
                        .next_back()
                        .context("no value after =")?
                        .parse()
                        .context("parse number")
                })
                .collect::<anyhow::Result<Vec<i64>>>()?;
            let position = (parts[0], parts[1], parts[2]);
            Ok(Moon {
                position,
                velocity: Vector::default(),
            })
        })
        .collect()
}

fn solve(input: &[Moon]) -> (i64, u64) {
    let mut moons = input.to_vec();
    let length = moons.len();
    let mut p1 = None;
    let mut px = None;
    let mut py = None;
    let mut pz = None;
    let mut x_positions = HashSet::new();
    let mut y_positions = HashSet::new();
    let mut z_positions = HashSet::new();

    for t in 0u64.. {
        for i in 0..length {
            calculate_accleration(&mut moons, i);
        }

        for moon in moons.iter_mut() {
            moon.update_position();
        }

        if t == 999 {
            p1 = Some(moons.iter().map(|m| m.total_energy()).sum());
        }

        if px.is_none() {
            let positions: Vec<(i64, i64)> = moons
                .iter()
                .map(|moon| (moon.position.0, moon.velocity.0))
                .collect();
            if !x_positions.insert(positions) {
                px = Some(t);
            }
        }

        if py.is_none() {
            let positions: Vec<(i64, i64)> = moons
                .iter()
                .map(|moon| (moon.position.1, moon.velocity.1))
                .collect();
            if !y_positions.insert(positions) {
                py = Some(t);
            }
        }

        if pz.is_none() {
            let positions: Vec<(i64, i64)> = moons
                .iter()
                .map(|moon| (moon.position.2, moon.velocity.2))
                .collect();
            if !z_positions.insert(positions) {
                pz = Some(t);
            }
        }

        if let (Some(p1_val), Some(tx), Some(ty), Some(tz)) = (p1, px, py, pz) {
            return (p1_val, lcm(lcm(tx, ty), tz));
        }
    }

    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generate(&input)?;
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

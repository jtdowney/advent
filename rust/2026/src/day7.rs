use anyhow::{Context, bail, ensure};
use z3::{SatResult, Solver, ast::Real};

type Point = (i64, i64);

#[derive(Debug, Clone, Copy)]
enum Position<'a> {
    Absolute(Point),
    Relative(i64, i64, &'a str),
    Halfway(&'a str, &'a str),
}

type Instructions<'a> = Vec<(&'a str, Position<'a>)>;

fn parse_instruction(line: &str) -> anyhow::Result<(&str, Position<'_>)> {
    let mut parts = line.split_ascii_whitespace();
    let key = parts.next().context("missing key")?;
    ensure!(parts.next() == Some("is"), "missing is");

    match parts.next() {
        Some("at") => {
            let (x, y) = parts
                .next()
                .and_then(|part| part.split_once(','))
                .context("missing position")?;
            let x = x.parse().context("invalid x coordinate")?;
            let y = y.parse().context("invalid y coordinate")?;
            Ok((key, Position::Absolute((x, y))))
        }
        Some("between") => {
            let a = parts.next().context("missing first")?;
            ensure!(parts.next() == Some("and"), "missing and");
            let b = parts.next().context("missing second")?;
            Ok((key, Position::Halfway(a, b)))
        }
        Some(part) => {
            let (x, y) = part.split_once(',').context("missing position")?;
            ensure!(parts.next() == Some("from"), "missing from");
            let x = x.parse().context("invalid x coordinate")?;
            let y = y.parse().context("invalid y coordinate")?;
            let a = parts.next().context("missing relative")?;
            Ok((key, Position::Relative(x, y, a)))
        }
        _ => bail!("invalid instruction"),
    }
}

fn generator(input: &str) -> anyhow::Result<Instructions<'_>> {
    input.lines().map(parse_instruction).collect()
}

fn point_vars(name: &str) -> (Real, Real) {
    (
        Real::new_const(format!("{name}_x")),
        Real::new_const(format!("{name}_y")),
    )
}

fn locate(target: &str, instructions: &Instructions) -> Option<Point> {
    let solver = Solver::new();
    for &(key, position) in instructions {
        let (kx, ky) = point_vars(key);
        match position {
            Position::Absolute((x, y)) => {
                solver.assert(kx.eq(Real::from_rational(x, 1)));
                solver.assert(ky.eq(Real::from_rational(y, 1)));
            }
            Position::Relative(dx, dy, a) => {
                let (ax, ay) = point_vars(a);
                solver.assert(kx.eq(&ax + Real::from_rational(dx, 1)));
                solver.assert(ky.eq(&ay + Real::from_rational(dy, 1)));
            }
            Position::Halfway(a, b) => {
                let (ax, ay) = point_vars(a);
                let (bx, by) = point_vars(b);
                solver.assert((&kx + &kx).eq(&ax + &bx));
                solver.assert((&ky + &ky).eq(&ay + &by));
            }
        }
    }

    let (tx, ty) = point_vars(target);
    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model()?;
            let (xn, xd) = model.eval(&tx, false)?.as_rational()?;
            let (yn, yd) = model.eval(&ty, false)?.as_rational()?;
            Some((xn / xd, yn / yd))
        }
        _ => None,
    }
}

fn part1(input: &Instructions) -> Option<String> {
    let (x, y) = locate("SHOVEL", input)?;
    Some(format!("{x},{y}"))
}

fn part2(input: &Instructions) -> Option<String> {
    let (x, y) = locate("X", input)?;
    Some(format!("{x},{y}"))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data).context("failed to compute part 1")?;
    let p2 = part2(&data).context("failed to compute part 2")?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(&generator(SAMPLE).unwrap()),
            Some("10185,13797".to_string())
        );
    }
}

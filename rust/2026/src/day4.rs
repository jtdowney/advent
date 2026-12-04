#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Green,
    Blue,
    Yellow,
    Orange,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'y' => Ok(Color::Yellow),
            'o' => Ok(Color::Orange),
            'v' => Ok(Color::Violet),
            _ => Err(anyhow::anyhow!("Invalid color character: {}", value)),
        }
    }
}

type Barcode = Vec<Option<Color>>;

fn generator(input: &str) -> anyhow::Result<Vec<Barcode>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '?' => Ok(None),
                    _ => Color::try_from(c).map(Some),
                })
                .collect()
        })
        .collect()
}

fn fits_period(barcode: &[Option<Color>], period: usize) -> bool {
    let (first, rest) = barcode.split_at(period);
    let mut pattern = first.to_vec();

    rest.chunks(period).all(|chunk| {
        pattern
            .iter_mut()
            .zip(chunk)
            .all(|(expected, &actual)| match (*expected, actual) {
                (_, None) => true,
                (None, Some(color)) => {
                    *expected = Some(color);
                    true
                }
                (Some(a), Some(b)) => a == b,
            })
    })
}

fn min_instructions(barcode: &Barcode) -> usize {
    (1..=barcode.len())
        .find(|&period| fits_period(barcode, period))
        .unwrap_or_default()
}

fn part1(input: &[Barcode]) -> usize {
    input.iter().map(min_instructions).sum()
}

fn part2(input: &[Barcode]) -> usize {
    let barcode = input.iter().flatten().copied().collect::<Vec<_>>();
    min_instructions(&barcode)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator("rgbrgbrgbr").unwrap()), 3);
        assert_eq!(part1(&generator("?rv").unwrap()), 2);
        assert_eq!(part1(&generator("o??v???y").unwrap()), 5);
        assert_eq!(part1(&generator("??bg?v??").unwrap()), 4);
        assert_eq!(part1(&generator("??b?????").unwrap()), 1);
        assert_eq!(part1(&generator("???").unwrap()), 1);
        assert_eq!(part1(&generator(SAMPLE).unwrap()), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(SAMPLE).unwrap()), 29);
    }
}

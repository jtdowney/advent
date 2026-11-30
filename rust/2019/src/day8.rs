const WIDTH: usize = 25;
const HEIGHT: usize = 6;

fn generate(input: &str) -> anyhow::Result<Vec<Vec<char>>> {
    let chars = input.trim().chars().collect::<Vec<char>>();
    let layers = chars
        .chunks(WIDTH * HEIGHT)
        .map(|layer| layer.to_vec())
        .collect::<Vec<Vec<char>>>();
    Ok(layers)
}

fn part1(layers: &[Vec<char>]) -> usize {
    let (layer, _) = layers
        .iter()
        .map(|layer| layer.iter().filter(|&c| *c == '0').count())
        .enumerate()
        .min_by_key(|&(_, count)| count)
        .unwrap();

    let ones = layers[layer].iter().filter(|&c| *c == '1').count();
    let twos = layers[layer].iter().filter(|&c| *c == '2').count();

    ones * twos
}

fn part2(layers: &[Vec<char>]) -> String {
    let mut result = String::new();
    result.push('\n');

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let offset = y * WIDTH + x;
            let pixel = layers
                .iter()
                .map(|layer| layer[offset])
                .find(|&pixel| pixel != '2');
            match pixel {
                Some('0') | None => result.push(' '),
                Some('1') => result.push('█'),
                _ => unreachable!(),
            }
        }
        result.push('\n');
    }

    result
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generate(&input)?;
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("Part 1: {p1}");
    println!("Part 2:{p2}");
    Ok(())
}

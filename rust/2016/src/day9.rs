use anyhow::anyhow;
use nom::{Finish, IResult, Parser};

fn marker(input: &[u8]) -> IResult<&[u8], (usize, usize)> {
    use nom::{
        bytes::complete::tag, character::complete::u32, combinator::map, sequence::delimited,
    };

    map(
        delimited(
            tag("("),
            |input| {
                let (input, length) = u32(input)?;
                let (input, _) = tag("x")(input)?;
                let (input, count) = u32(input)?;
                Ok((input, (length, count)))
            },
            tag(")"),
        ),
        |(length, count)| (length as usize, count as usize),
    )
    .parse(input)
}

fn decompress(mut input: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut decompressed = Vec::with_capacity(input.len() * 2);
    if !input.contains(&b'(') {
        return Ok(input.to_vec());
    }

    while let Some(i) = input.iter().position(|&b| b == b'(') {
        decompressed.extend_from_slice(&input[..i]);

        let (rest, (length, count)) = marker
            .parse(&input[i..])
            .finish()
            .map_err(|e| anyhow!("Error parsing marker: {:?}", e))?;
        let (data, rest) = rest.split_at(length);

        decompressed.extend(data.iter().cycle().take(length * count));
        input = rest;
    }

    Ok(decompressed)
}

fn solve(input: &[u8]) -> anyhow::Result<(usize, usize)> {
    let mut data = decompress(input)?;
    let p1 = data.len();

    loop {
        let next = decompress(&data)?;
        if next.len() == data.len() {
            break;
        }

        data = next;
    }

    Ok((p1, data.len()))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let (p1, p2) = solve(input.as_bytes())?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

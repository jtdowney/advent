use serde_json::Value;

fn generator(input: &str) -> serde_json::Result<Value> {
    serde_json::from_str(input)
}

fn part1(input: &Value) -> i64 {
    let mut search = Vec::new();
    search.push(input.clone());

    let mut value = 0;
    while let Some(current) = search.pop() {
        match current {
            Value::Number(n) => value += n.as_i64().unwrap(),
            Value::Array(values) => {
                search.extend_from_slice(&values);
            }
            Value::Object(map) => {
                search.extend(map.values().cloned());
            }
            _ => {}
        }
    }

    value
}

fn part2(input: &Value) -> i64 {
    let mut search = Vec::new();
    search.push(input.clone());

    let mut value = 0;
    while let Some(current) = search.pop() {
        match current {
            Value::Number(n) => value += n.as_i64().unwrap(),
            Value::Array(values) => {
                search.extend_from_slice(&values);
            }
            Value::Object(map) => {
                let red = map.values().any(|v| v == &Value::from("red"));
                if !red {
                    search.extend(map.values().cloned());
                }
            }
            _ => {}
        }
    }

    value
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

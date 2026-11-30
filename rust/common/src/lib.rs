use std::{env, fs};

use anyhow::Context;

pub fn read_input() -> anyhow::Result<String> {
    let path = env::args().nth(1).context("missing input file path")?;
    let raw = fs::read_to_string(&path).with_context(|| format!("reading input file {path}"))?;

    Ok(raw.trim_ascii_end().to_string())
}

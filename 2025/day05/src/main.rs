use anyhow::{Context, Result};
use std::range::RangeInclusive;

fn parse_input(input: &str) -> Result<(Vec<RangeInclusive<u64>>, Vec<u64>)> {
    let lines: Vec<_> = input.lines().map(|s| s.to_string()).collect();

    let empty_line_idx = lines
        .iter()
        .position(String::is_empty)
        .context("no blank line")?;

    let ranges = lines.get(0..empty_line_idx).context("no ranges")?;
    let ids = lines.get(empty_line_idx + 1..).context("no IDs")?;

    let ranges: Vec<_> = ranges
        .iter()
        .map(|s| {
            let (a, b) = s.trim().split_once('-').context("no '-' found")?;
            let (start, last) = (a.parse()?, b.parse()?);
            Ok(RangeInclusive { start, last })
        })
        .collect::<Result<_>>()?;

    let ids: Vec<u64> = ids
        .iter()
        .map(|s| s.parse::<u64>().with_context(|| format!("bad ID {s}")))
        .collect::<Result<Vec<_>>>()?;

    Ok((ranges, ids))
}

fn main() -> Result<()> {
    let input = include_str!("shortinput.txt");
    println!("{}", input);

    let (ranges, ids) = parse_input(input)?;
    println!("Ranges: {:?}", ranges);
    println!("IDs: {:?}", ids);

    Ok(())
}

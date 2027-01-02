use std::collections::HashSet;
use std::range::RangeInclusive;
use anyhow::{Context, Result};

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

fn are_overlapped<T: PartialOrd>(r0: &RangeInclusive<T>, r1: &RangeInclusive<T>) -> bool {
    if r1.start < r0.start {
        return are_overlapped(r1, r0);
    }
    r0.contains(&r1.start)
}

fn simplify_ranges(ranges: Vec<RangeInclusive<u64>>) -> Vec<RangeInclusive<u64>> {
    let n = ranges.len();
    let mut new_ranges = Vec::with_capacity(n);
    let mut overlapped = HashSet::new();
    for i in 0..n {
        if overlapped.contains(&i) {
            continue;
        }
        let mut r = ranges[i];
        for j in (i + 1)..n {
            if overlapped.contains(&j) {
                continue;
            }
            // println!("checking   {i} and {j}: {:?}, {:?}", r, ranges[j]);
            if are_overlapped(&r, &ranges[j]) {
                r = RangeInclusive {
                    start: std::cmp::min(r.start, ranges[j].start),
                    last: std::cmp::max(r.last,  ranges[j].last)
                };
                // println!("duplicated {i} and {j}: {:?}, {:?} ==> {:?}", r, ranges[j], r);
                overlapped.insert(j);
            }
        }
        new_ranges.push(r);
    }
    if overlapped.is_empty() {
        new_ranges
    } else {
        simplify_ranges(new_ranges)
    }
}

fn main() -> Result<()> {
    let input = include_str!("input.txt");
    // println!("{}", input);

    let (ranges, ids) = parse_input(input)?;
    let ranges = simplify_ranges(ranges);
    // println!("Ranges: {:?}", ranges);

    let fresh_ids_count = ids
        .iter()
        .filter(|&&id| ranges.iter().any(|range| range.contains(&id)))
        .count();
    println!("Result: {}", fresh_ids_count);
    assert!(fresh_ids_count == 3 || fresh_ids_count == 896);

    Ok(())
}

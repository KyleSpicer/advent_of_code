//! AoC 2026 Day 1

use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");

enum Rank {
    Highest,
    Lowest,
}

/// Counts how often each ID appears in the file at `path` and returns up to
/// `list_size` `(id, count)` pairs, ordered by `rank`. Ties put the smaller ID first.
///
/// # Errors
///
/// Returns an error if the file can't be read or a line isn't a valid integer.
fn find_rank(
    path: &str,
    rank: Rank,
    list_size: usize,
) -> Result<Vec<(i64, usize)>, Box<dyn Error>> {
    // Map each ID to how many times it appears.
    let mut counts: HashMap<i64, usize> = HashMap::new();

    // read in file and populate hashmap
    for line in aoc::read_lines(path)? {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // or_default inserts the type's (i64) default of 0
        *counts.entry(line.parse()?).or_default() += 1;
    }

    // A HashMap has no order, so move the pairs into a Vec to sort them.
    let mut pairs: Vec<_> = counts.into_iter().collect();

    // Sort by count, then by ID. Reverse(count) puts the highest counts first.
    match rank {
        Rank::Highest => pairs.sort_by_key(|&(num, count)| (Reverse(count), num)),
        Rank::Lowest => pairs.sort_by_key(|&(num, count)| (count, num)),
    }

    pairs.truncate(list_size);
    Ok(pairs)
}

fn solve(path: &str, rank: Rank) -> Result<i64, Box<dyn Error>> {
    let pairs = find_rank(path, rank, 3)?;
    Ok(pairs.iter().map(|&(id, _)| id).product())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Part One: {}", solve(INPUT_PATH, Rank::Highest)?);
    println!("Part Two: {}", solve(INPUT_PATH, Rank::Lowest)?);
    Ok(())
}

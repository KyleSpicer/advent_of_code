//! AoC 2026 Day 1

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "\\input.txt");

fn main() -> std::io::Result<()> {
    println!("Path = {INPUT_PATH}");

    // read input.txt into lines
    let lines = aoc::read_lines(INPUT_PATH)?;

    // print lines
    for line in &lines {
        println!("{line}");
    }

    Ok(())
}
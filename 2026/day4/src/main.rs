use std::fs;
use std::io;
use tracing::info;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/files/input.txt");

fn check(barcode: &[u8], num_instructions: usize) -> bool {
    if num_instructions == barcode.len() {
        return true;
    }

    for i in 0..num_instructions {
        let mut slot_color: Option<u8> = None;
        for j in (i..barcode.len()).step_by(num_instructions) {
            if barcode[j] == b'?' {
                continue;
            }

            match slot_color {
                None => slot_color = Some(barcode[j]),
                Some(v) if v != barcode[j] => return false,
                Some(_) => {}
            }
        }
    }
    true
}

fn min_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&d| check(barcode, d))
        .unwrap_or(0)
}

fn part_one(barcodes: &[&str]) -> usize {
    let mut total: usize = 0;

    for barcode in barcodes {
        let num_instructions = min_instructions(barcode.as_bytes());
        info!("{} -> {}", barcode, num_instructions);
        total += num_instructions;
    }

    total
}

fn part_two(barcodes: &[&str]) -> usize {
    let giant: String = barcodes.iter().copied().collect();
    let answer = min_instructions(giant.as_bytes());
    answer
}

fn main() -> io::Result<()> {
    tracing_subscriber::fmt::init();

    // part one
    let contents = fs::read_to_string(INPUT_PATH)?;
    let barcodes: Vec<&str> = contents.lines().map(str::trim).collect();

    println!("Part One: {}", part_one(&barcodes));
    println!("Part Two: {}", part_two(&barcodes));

    Ok(())
}

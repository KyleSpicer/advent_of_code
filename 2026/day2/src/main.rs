use std::collections::HashMap;
use std::error::Error;
use std::sync::LazyLock;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/files/input.txt");
const ROYGBV_SIZE: i32 = 6;

static COLORS: LazyLock<HashMap<char, i32>> =
    LazyLock::new(|| HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]));

fn part_one(program: &str) -> Result<i32, Box<dyn Error>> {
    let mut distance = 0;
    let mut previous_pos = 0; // starting point

    for instruction in program.trim().chars() {
        let curr_pos = COLORS[&instruction];

        let step = (curr_pos - previous_pos).rem_euclid(ROYGBV_SIZE);

        if step == 0 {
            distance += ROYGBV_SIZE;
        } else {
            distance += step;
        }

        previous_pos = curr_pos;
    }

    Ok(distance)
}

fn part_two(program: &str) -> Result<i32, Box<dyn Error>> {
    // copys program into a list of chars
    let mut chars: Vec<char> = program.trim().chars().collect();
    let mut pos = 0; // starts at 0
    let mut distance = 0;

    while !chars.is_empty() {
        let mut best_idx = 0;
        let mut best_step = 0;

        for (idx, c) in chars.iter().enumerate() {
            let mut step = (COLORS[c] - pos).rem_euclid(ROYGBV_SIZE);
            if step == 0 {
                step = ROYGBV_SIZE;
            }
            if step > best_step {
                best_step = step;
                best_idx = idx;
            }
        }

        let c = chars.remove(best_idx);
        pos = COLORS[&c];
        distance += best_step;
    }

    Ok(distance)
}

fn main() -> Result<(), Box<dyn Error>> {
    // read in input first
    let program = std::fs::read_to_string(INPUT_PATH)?;

    let distance = part_one(&program)?;
    println!("Part One: {}", distance);

    let distance = part_two(&program)?;
    println!("Part One: {}", distance);

    Ok(())
}

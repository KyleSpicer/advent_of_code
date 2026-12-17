use std::fs::File;
use std::io::{self, BufRead, BufReader};

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/files/example.txt");

#[derive(Debug, Default)]
struct Info {
    seed: String,
    password_start: usize,
    password_len: usize,
}

fn part_one(info: &Info) -> String {
    let mut password = info.seed.to_string(); // owned copy I can modify
    let mut start_pos: usize = 0; // start position in string
    let mut steps: usize = 1; // length of chars

    while password.len() < info.password_len + info.password_start {
        let reversed_chunk: String = password[start_pos..(start_pos + steps)]
            .chars()
            .rev()
            .collect();
        password.push_str(&reversed_chunk);

        println!("Step {}: {}, {}", steps, reversed_chunk, password);

        start_pos += 1;
        steps += 1;
    }

    password[(info.password_start - 1)..((info.password_start - 1) + info.password_len)].to_string()
}

fn main() -> io::Result<()> {
    let mut info = Info::default();

    // open file, instantiate buff reader
    let file = File::open(INPUT_PATH)?;
    let reader = BufReader::new(file);

    // populate info struct with input information
    for line in reader.lines() {
        let line = line?; // unwraps the Result<String, io::Error>
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };

        match k.trim() {
            "Seed" => info.seed = v.trim().to_string(),
            "Password start" => info.password_start = v.trim().parse().unwrap_or(0),
            "Password length" => info.password_len = v.trim().parse().unwrap_or(0),
            _ => {}
        }
    }

    println!("Part One: {}", part_one(&info));

    Ok(())
}

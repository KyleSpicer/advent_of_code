use std::collections::HashSet;
use std::fs;
use std::io;

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/files/input.txt");

fn press(button: &str, num: u64) -> u64 {
    let result = if button == "oct" {
        format!("{:o}", num).parse::<u64>().unwrap()
    } else if button == "bksp" {
        num / 10
    } else if let Some((from, to)) = button.split_once("->") {
        num.to_string().replace(from, to).parse::<u64>().unwrap()
    } else if let Some(rest) = button.strip_prefix('*') {
        num * rest.parse::<u64>().unwrap()
    } else if let Some(rest) = button.strip_prefix('/') {
        num / rest.parse::<u64>().unwrap()
    } else {
        num * 10 + button.parse::<u64>().unwrap()
    };

    // part two
    if result > 9999 { num } else { result }
}

fn part_one(buttons: &[String], presses: usize) -> u64 {
    // seen is every num reached, starting from 0
    let mut seen: HashSet<u64> = HashSet::from([0]);
    // frontier is only nums discovered in most recent round
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    // repeat once per press. Each pass is one level of presses.
    for _ in 0..presses {
        // new nums this round that we haven't seen
        let mut new = HashSet::new();

        // take each num from previous round
        for &num in &frontier {
            // try every button on current num
            for button in buttons {
                // apply button press to num and get result
                let result = press(button, num);
                if !seen.contains(&result) {
                    new.insert(result);
                }
            }
        }
        // add this rounds nums to overall seen set
        seen.extend(&new);

        // next round, only press buttons on new numbers.
        frontier = new;
    }

    seen.iter().sum()
}

fn part_two(buttons: &[String]) -> u64 {
    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    while !frontier.is_empty() {
        let mut new = HashSet::new();

        for &num in &frontier {
            for button in buttons {
                let result = press(button, num);
                if !seen.contains(&result) {
                    new.insert(result);
                }
            }
        }

        seen.extend(&new);
        frontier = new;
    }

    seen.iter().sum()
}

fn main() -> io::Result<()> {
    let contents = fs::read_to_string(INPUT_PATH)?
        .replace('[', "")
        .replace(']', "");
    let buttons: Vec<String> = contents.split_whitespace().map(|s| s.to_string()).collect();

    println!("Part One: {}", part_one(&buttons, 3));
    println!("Part Two: {}", part_two(&buttons));

    Ok(())
}

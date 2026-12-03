use std::collections::VecDeque;
use std::error::Error;
use std::{fs, io, path::Path};

const INPUT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/files/input.txt");
const STARTING_POINT: char = '#';

fn generate_grid_from_file(path: impl AsRef<Path>) -> io::Result<Vec<Vec<char>>> {
    // read in file as one string.
    let data: String = fs::read_to_string(path)?;

    let mut grid: Vec<Vec<char>> = Vec::new();

    // split file data into lines, then split each line into chars
    for line in data.lines() {
        let row: Vec<char> = line.chars().collect();
        grid.push(row);
    }

    Ok(grid)
}

fn is_cell(grid: &[Vec<char>], row: usize, col: usize, target: char) -> bool {
    grid.get(row)
        .and_then(|r| r.get(col))
        .is_some_and(|&ch| ch == target)
}

fn is_cell_signed(grid: &[Vec<char>], row: isize, col: isize, target: char) -> bool {
    if row < 0 || col < 0 {
        return false;
    }

    is_cell(grid, row as usize, col as usize, target)
}
fn get_square_count(row: usize, col: usize, grid: &[Vec<char>]) -> Result<i32, Box<dyn Error>> {
    let mut num_squares = 0;

    // find number of second corners from starting point
    let mut queue: VecDeque<usize> = VecDeque::new();

    for c in (col + 1)..grid[row].len() {
        if grid[row][c] == STARTING_POINT {
            queue.push_back(c);
        }
    }

    // get difference between first and second corners
    while let Some(second_col) = queue.pop_front() {
        // get difference between first and second corners
        let distance = second_col - col;
        let below = row + distance;

        // bottom-left / bottom-right corners
        if is_cell(grid, below, col, STARTING_POINT)
            && is_cell(grid, below, second_col, STARTING_POINT)
        {
            num_squares += 1;
        }
    }

    Ok(num_squares)
}

fn get_square_count_p2(row: usize, col: usize, grid: &[Vec<char>]) -> i32 {
    let (r, c) = (row as isize, col as isize);
    let height = grid.len() as isize;
    let width = grid[row].len() as isize;
    let mut num_squares = 0;

    // vector = (a, b): a steps down, b steps right
    for a in 1..height.max(width) {
        for b in 0..height.max(width) {
            // rot(v) = (-b, a)
            let c1 = (r + a, c + b); // second
            let c2 = (r + a - b, c + b + a); // third
            let c3 = (r - b, c + a); // fourth

            if is_cell_signed(grid, c1.0, c1.1, STARTING_POINT)
                && is_cell_signed(grid, c2.0, c2.1, STARTING_POINT)
                && is_cell_signed(grid, c3.0, c3.1, STARTING_POINT)
            {
                num_squares += 1
            }
        }
    }

    num_squares
}
fn part_one(grid: &[Vec<char>]) -> Result<i32, Box<dyn Error>> {
    let mut num_squares = 0;

    for row in 0..grid.len() - 1 {
        for (col, &curr_char) in grid[row].iter().enumerate() {
            if curr_char == STARTING_POINT {
                // valid starting point
                num_squares += get_square_count(row, col, &grid)?;
            }
        }
    }

    Ok(num_squares)
}

fn part_two(grid: &[Vec<char>]) -> Result<i32, Box<dyn Error>> {
    let mut num_squares = 0;

    for row in 0..grid.len() - 1 {
        for (col, &curr_char) in grid[row].iter().enumerate() {
            if curr_char == STARTING_POINT {
                // valid starting point
                num_squares += get_square_count_p2(row, col, &grid);
            }
        }
    }

    Ok(num_squares)
}

fn main() -> io::Result<()> {
    let grid = generate_grid_from_file(INPUT_PATH)?;

    let p1 = part_one(&grid);
    println!("Part One: {:?}", p1);

    let p2 = part_two(&grid);
    println!("Part Two: {:?}", p2);

    Ok(())
}

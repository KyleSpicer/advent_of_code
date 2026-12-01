//! Shared helpers for Advent of Code (2026) solutions.

use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Reads a text file and returns its lines as a vector of strings.
///
/// Line endings ('\n' or '\r\n') are removed from each line.
///
/// # Errors
///
/// Returns an [`io::Error`] if the file can't be opened or a line
/// can't be read (for example, if it isn't valid UTF-8).
///
/// # Examples
///
/// ```no_run
/// let lines = aoc::read_lines("input.txt")?;
/// for line in &lines {
///     println!("{line}");
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn read_lines(path: impl AsRef<Path>) -> io::Result<Vec<String>> {
    let file: File = File::open(path)?; // open file or return the error
    let reader: BufReader<File> = BufReader::new(file); // wrap file in a buffered reader

    // iterator of io::Result<String>
    // gather into a Vector or return the error
    // return the lines, wrapped in Ok
    let lines: Vec<String> = reader.lines().collect::<io::Result<Vec<String>>>()?;
    Ok(lines)
}




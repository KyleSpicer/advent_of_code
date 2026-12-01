fn main() -> std::io::Result<()> {
    
    // create file path
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "\\input.txt");
    println!("Path = {path}");
    
    // read input.txt into lines
    let lines = aoc::read_lines(path)?;
    
    // print lines
    for line in &lines {
        println!("{line}");
    }

    Ok(())
}
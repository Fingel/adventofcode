use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mass: i32 = contents
        .lines()
        .filter_map(|f| f.parse::<i32>().map(|i| (i / 3) - 2).ok())
        .sum();
    println!("{}", mass);
    Ok(())
}

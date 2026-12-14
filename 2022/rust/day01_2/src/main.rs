use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<&str> = contents.lines().collect();
    let result = count_calories(&input);
    println!("{}", result);
    Ok(())
}

fn count_calories(input: &[&str]) -> i32 {
    let mut all: Vec<i32> = input
        .split(|l| l.is_empty())
        .map(|g| g.iter().filter_map(|f| f.parse::<i32>().ok()).sum())
        .collect();
    all.sort();
    all[all.len() - 3..].iter().sum()
}

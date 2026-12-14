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
    let mut largest = 0;
    for group in input.split(|l| l.is_empty()) {
        let total: i32 = group.iter().filter_map(|f| f.parse::<i32>().ok()).sum();
        if total > largest {
            largest = total;
        }
    }
    largest
}

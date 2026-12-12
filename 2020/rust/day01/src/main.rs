use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<i32> = contents
        .lines()
        .filter_map(|i| i.parse::<i32>().ok())
        .collect();
    let result = multiply_entries(input);
    assert_eq!(result, 197451);
    println!("{}", result);
    Ok(())
}

fn multiply_entries(input: Vec<i32>) -> i32 {
    for (outer, i) in input.iter().enumerate() {
        for j in input[outer..].iter() {
            if i + j == 2020 {
                return i * j;
            }
        }
    }
    0
}

use std::fs::File;
use std::io::prelude::*;
use std::iter::zip;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<&str> = contents.lines().collect();
    let result = calc_distance(&input);
    assert_eq!(result, 2176849);
    println!("{}", result);
    Ok(())
}

fn calc_distance(input: &[&str]) -> i32 {
    let mut arr_1: Vec<i32> = Vec::new();
    let mut arr_2: Vec<i32> = Vec::new();
    for l in input {
        for (i, n) in l.split_whitespace().enumerate() {
            if i % 2 == 0 {
                arr_1.push(n.parse::<i32>().unwrap())
            } else {
                arr_2.push(n.parse::<i32>().unwrap())
            }
        }
    }
    arr_1.sort();
    arr_2.sort();
    zip(arr_1, arr_2).map(|(a, b)| (a - b).abs()).sum()
}

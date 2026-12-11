use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mass: i32 = contents
        .lines()
        .filter_map(|i| i.parse::<i32>().map(|i| calculate_fuel(i / 3 - 2)).ok())
        .sum();
    println!("{}", mass);
    assert_eq!(mass, 5056172);
    Ok(())
}

fn calculate_fuel(input: i32) -> i32 {
    let next = input / 3 - 2;
    if next <= 0 {
        input
    } else {
        input + calculate_fuel(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        assert_eq!(calculate_fuel(100756 / 3 - 2), 50346);
    }

    #[test]
    fn test_it_again() {
        assert_eq!(calculate_fuel(1969 / 3 - 2), 966);
    }
}

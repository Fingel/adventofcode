use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<&str> = contents.lines().collect();
    let result = count_calibration(&input);
    println!("{}", result);
    Ok(())
}

fn count_calibration(input: &[&str]) -> i32 {
    input
        .iter()
        .map(|&s| {
            let numbers: Vec<char> = s.chars().filter(|c| c.is_numeric()).collect();
            if numbers.is_empty() {
                0
            } else {
                let mut combined: String = String::new();
                combined.push(numbers[0]);
                combined.push(numbers[numbers.len() - 1]);
                combined.parse::<i32>().unwrap()
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_them() {
        let input = vec!["1abc2", "pqr3stu8vwx", "a1b2c3d4e5f", "treb7uchet"];
        assert_eq!(count_calibration(&input), 142);
    }
}

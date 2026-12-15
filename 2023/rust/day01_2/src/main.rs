use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<&str> = contents.lines().collect();
    let result = count_calibration(&input);
    assert_eq!(result, 53515);
    println!("{}", result);
    Ok(())
}

fn count_calibration(input: &[&str]) -> i32 {
    input
        .iter()
        .map(|&s| {
            let numbers: Vec<char> = s
                .replace("one", "o1e")
                .replace("two", "t2o")
                .replace("three", "t3e")
                .replace("four", "f4r")
                .replace("five", "f5e")
                .replace("six", "s6x")
                .replace("seven", "s7n")
                .replace("eight", "e8t")
                .replace("nine", "n9e")
                .chars()
                .filter(|c| c.is_numeric())
                .collect();
            if numbers.is_empty() {
                0
            } else {
                [*numbers.first().unwrap(), *numbers.last().unwrap()]
                    .iter()
                    .collect::<String>()
                    .parse::<i32>()
                    .unwrap()
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_them() {
        let input = vec![
            "two1nine",
            "eightwothree",
            "abcone2threexyz",
            "xtwone3four",
            "4nineeightseven2",
            "zoneight234",
            "7pqrstsixteen",
        ];
        assert_eq!(count_calibration(&input), 281);
    }
}

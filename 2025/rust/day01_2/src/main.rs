use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<&str> = contents.lines().collect();
    let result = count_zero(&input);
    assert_eq!(result, 6634);
    println!("{}", result);
    Ok(())
}

fn count_zero(input: &[&str]) -> i32 {
    let mut current: i32 = 50;
    let mut visited_zeros = 0;
    for d in input {
        let num = {
            let num = d[1..].parse::<i32>().unwrap();
            if d[0..1] == *"L" { -num } else { num }
        };
        let previous = current;
        current += num;
        let mut crossings = (current.div_euclid(100) - previous.div_euclid(100)).abs();
        if num.is_negative() {
            if previous == 0 {
                crossings -= 1;
            }
            if current.rem_euclid(100) == 0 {
                crossings += 1;
            }
        }
        visited_zeros += crossings;
        current = current.rem_euclid(100);
    }
    visited_zeros
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = &[
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ];
        assert_eq!(count_zero(input), 6);
    }

    #[test]
    fn test_one() {
        assert_eq!(count_zero(&["L50", "R50"]), 1);
        assert_eq!(count_zero(&["L50", "L50"]), 1);
        assert_eq!(count_zero(&["R50", "L50"]), 1);
        assert_eq!(count_zero(&["R50", "R50"]), 1);
    }

    #[test]
    fn test_two() {
        assert_eq!(count_zero(&["L150", "L50"]), 2);
        assert_eq!(count_zero(&["L150", "R50"]), 2);
        assert_eq!(count_zero(&["R150", "L50"]), 2);
        assert_eq!(count_zero(&["R150", "R50"]), 2);
    }
}

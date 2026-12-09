use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<i32> = contents
        .chars()
        .filter_map(|c| c.to_string().parse::<i32>().ok())
        .collect();
    let result = sum_of_all(&input);
    println!("{}", result);
    Ok(())
}

fn sum_of_all(input: &[i32]) -> i32 {
    let sum: i32 = if let Some(first) = input.first()
        && let Some(last) = input.last()
        && first == last
    {
        *first
    } else {
        0
    };
    input
        .windows(2)
        .filter(|&a| a[0] == a[1])
        .map(|a| a[0])
        .sum::<i32>()
        + sum
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_three() {
        assert_eq!(sum_of_all(&[1, 1, 2, 2]), 3);
    }

    #[test]
    fn test_four() {
        assert_eq!(sum_of_all(&[1, 1, 1, 1]), 4);
    }

    #[test]
    fn test_zero() {
        assert_eq!(sum_of_all(&[1, 2, 3, 4]), 0);
    }

    #[test]
    fn test_nine() {
        assert_eq!(sum_of_all(&[9, 1, 2, 1, 2, 1, 2, 9]), 9);
    }
}

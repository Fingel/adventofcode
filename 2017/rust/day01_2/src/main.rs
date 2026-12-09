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
    input
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let position = ((input.len() / 2) + i) % input.len();
            if *n == input[position] { Some(n) } else { None }
        })
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_six() {
        assert_eq!(sum_of_all(&[1, 2, 1, 2]), 6);
    }

    #[test]
    fn test_zero() {
        assert_eq!(sum_of_all(&[1, 2, 2, 1]), 0);
    }

    #[test]
    fn test_four() {
        assert_eq!(sum_of_all(&[1, 2, 3, 4, 2, 5]), 4);
    }

    #[test]
    fn test_twelve() {
        assert_eq!(sum_of_all(&[1, 2, 3, 1, 2, 3]), 12);
    }

    #[test]
    fn test_four_agane() {
        assert_eq!(sum_of_all(&[1, 2, 1, 3, 1, 4, 1, 5]), 4);
    }
}

use std::collections::HashSet;
use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let changes: Vec<i32> = contents
        .lines()
        .filter_map(|f| f.parse::<i32>().ok())
        .collect();
    let result = get_first_repeat(&changes);
    assert_eq!(result, 71892);
    println!("{}", result);
    Ok(())
}

fn get_first_repeat(changes: &[i32]) -> i32 {
    let mut frequencies: HashSet<i32> = HashSet::new();
    let mut frequency = 0;
    loop {
        for change in changes {
            if !frequencies.insert(frequency) {
                return frequency;
            }
            frequency += change;
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_zero() {
        assert_eq!(get_first_repeat(&[1, -1]), 0);
    }

    #[test]
    fn test_ten() {
        assert_eq!(get_first_repeat(&[3, 3, 4, -2, -4]), 10);
    }

    #[test]
    fn test_five() {
        assert_eq!(get_first_repeat(&[-6, 3, 8, 5, -6]), 5);
    }
}

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let instructions: Vec<&str> = contents.split(",").map(|s| s.trim()).collect();
    let result = distance(&instructions);
    println!("{}", result);
    Ok(())
}

fn distance(instructions: &[&str]) -> i32 {
    // North east south west
    // 0     1    2     3
    let mut start = (0, 0);
    let mut direction: i32 = 0;
    for instruction in instructions {
        let ic: Vec<char> = instruction.chars().collect();
        direction = if ic[0] == 'L' {
            (direction - 1).rem_euclid(4)
        } else {
            (direction + 1).rem_euclid(4)
        };
        let dist: i32 = ic[1..].iter().collect::<String>().parse().unwrap();
        match direction {
            0 => start = (start.0, start.1 + dist),
            1 => start = (start.0 + dist, start.1),
            2 => start = (start.0, start.1 - dist),
            3 => start = (start.0 - dist, start.1),
            _ => {}
        }
    }
    start.0.abs() + start.1.abs()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_five() {
        let instructions = ["R2", "L3"];
        assert_eq!(distance(&instructions), 5)
    }

    #[test]
    fn test_two() {
        let instructions = ["R2", "R2", "R2"];
        assert_eq!(distance(&instructions), 2)
    }

    #[test]
    fn test_twelve() {
        let instructions = ["R5", "L5", "R5", "R3"];
        assert_eq!(distance(&instructions), 12)
    }

    #[test]
    fn test_zero() {
        let instructions = ["L5", "L5", "L5", "L5", "L5", "L5", "L5", "L5"];
        assert_eq!(distance(&instructions), 0);
    }
}

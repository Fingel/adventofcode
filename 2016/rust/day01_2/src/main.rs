use std::collections::HashSet;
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
    let mut visited: HashSet<(i32, i32)> = HashSet::new();
    visited.insert((0, 0));
    for instruction in instructions {
        let ic: Vec<char> = instruction.chars().collect();
        direction = if ic[0] == 'L' {
            (direction - 1).rem_euclid(4)
        } else {
            (direction + 1).rem_euclid(4)
        };
        let dist: i32 = ic[1..].iter().collect::<String>().parse().unwrap();
        for _ in 1..=dist {
            start = match direction {
                0 => (start.0, start.1 + 1),
                1 => (start.0 + 1, start.1),
                2 => (start.0, start.1 - 1),
                3 => (start.0 - 1, start.1),
                _ => (start.0, start.1),
            };
            if !visited.insert(start) {
                return start.0.abs() + start.1.abs();
            }
        }
    }
    unreachable!("Never visited a point twice")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_four() {
        let instructions = ["R8", "R4", "R4", "R8"];
        assert_eq!(distance(&instructions), 4)
    }
}

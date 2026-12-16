use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<&str> = contents.lines().collect();
    let result = count_zero(&input);
    println!("{}", result);
    Ok(())
}

fn count_zero(input: &[&str]) -> i32 {
    let mut pos = 50;
    let mut landings = 0;
    for d in input {
        let num = {
            let num = d[1..].parse::<i32>().unwrap();
            if d[0..1] == *"L" { -num } else { num }
        };
        pos = (pos + num).rem_euclid(100);
        if pos == 0 {
            landings += 1;
        }
    }
    landings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = &[
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ];
        assert_eq!(count_zero(input), 3);
    }
}

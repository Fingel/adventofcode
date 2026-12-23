fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let code = checksum(&input);
    println!("{}", code);
    Ok(())
}

fn checksum(input: &[&str]) -> i32 {
    let mut twice = 0;
    let mut thrice = 0;
    for i in input {
        let mut found_twice = false;
        let mut found_thrice = false;
        for c in i.chars() {
            if i.chars().filter(|&j| j == c).count() == 2 && !found_twice {
                twice += 1;
                found_twice = true;
            }
            if i.chars().filter(|&j| j == c).count() == 3 && !found_thrice {
                thrice += 1;
                found_thrice = true;
            }
        }
    }
    twice * thrice
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = [
            "abcdef", "bababc", "abbcde", "abcccd", "aabcdd", "abcdee", "ababab",
        ];
        assert_eq!(checksum(&input), 12);
    }
}

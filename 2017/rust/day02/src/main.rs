fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let code = checksum(&input);
    println!("{}", code);
    Ok(())
}

fn checksum(input: &[&str]) -> i32 {
    input
        .iter()
        .map(|l| {
            let nums: Vec<i32> = l
                .split_whitespace()
                .filter_map(|c| c.parse::<i32>().ok())
                .collect();
            let max = nums.iter().max().unwrap();
            let min = nums.iter().min().unwrap();
            max - min
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = ["5 1 9 5", "7 5 3", "2 4 6 8"];
        assert_eq!(checksum(&input), 18);
    }
}

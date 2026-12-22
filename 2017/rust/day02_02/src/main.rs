use itertools::Itertools;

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
            for (a, b) in nums.iter().cartesian_product(&nums) {
                if a % b == 0 && a != b {
                    return a / b;
                }
            }
            0
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = ["5 9 2 8", "9 4 7 3", "3 8 6 5"];
        assert_eq!(checksum(&input), 9);
    }
}

fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let total = total_sq_ft(&input);
    assert_eq!(total, 1588178);
    println!("{}", total);
    Ok(())
}

fn total_sq_ft(input: &[&str]) -> i32 {
    input
        .iter()
        .map(|l| {
            let sides: Vec<i32> = l.split('x').filter_map(|s| s.parse::<i32>().ok()).collect();
            let mut areas: Vec<i32> = vec![
                2 * sides[0] * sides[1],
                2 * sides[1] * sides[2],
                2 * sides[2] * sides[0],
            ];
            areas.sort();
            let min = areas[0] / 2;
            areas.iter().sum::<i32>() + min
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        assert_eq!(total_sq_ft(&["2x3x4"]), 58);
    }
    #[test]
    fn test_it_again() {
        assert_eq!(total_sq_ft(&["1x1x10"]), 43);
    }
}

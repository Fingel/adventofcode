fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let total = total_ribbon_feet(&input);
    assert_eq!(total, 3783758);
    println!("{}", total);
    Ok(())
}

fn total_ribbon_feet(input: &[&str]) -> i32 {
    input
        .iter()
        .map(|l| {
            let mut sides: Vec<i32> = l.split('x').filter_map(|s| s.parse::<i32>().ok()).collect();
            sides.sort();
            let to_wrap = sides[0] * 2 + sides[1] * 2;
            let for_bow = sides[0] * sides[1] * sides[2];
            to_wrap + for_bow
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        assert_eq!(total_ribbon_feet(&["2x3x4"]), 34);
    }
    #[test]
    fn test_it_again() {
        assert_eq!(total_ribbon_feet(&["1x1x10"]), 14);
    }
}

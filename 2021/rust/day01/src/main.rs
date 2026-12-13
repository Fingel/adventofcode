use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let input: Vec<i32> = contents
        .lines()
        .filter_map(|i| i.parse::<i32>().ok())
        .collect();
    let result = count_increases(&input);
    println!("{}", result);
    Ok(())
}

fn count_increases(input: &[i32]) -> usize {
    input.windows(2).filter(|&w| w[1] > w[0]).count()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_it() {
        assert_eq!(
            count_increases(&[199, 200, 208, 210, 200, 207, 240, 269, 260, 263]),
            7
        );
    }
}

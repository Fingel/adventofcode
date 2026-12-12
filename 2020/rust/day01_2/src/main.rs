use itertools::Itertools;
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
    let result = multiply_entries(&input);
    println!("{}", result);
    Ok(())
}

fn multiply_entries(input: &[i32]) -> i32 {
    for (i, (j, k)) in input
        .iter()
        .cartesian_product(input.iter().cartesian_product(input.iter()))
    {
        if i + j + k == 2020 {
            return i * j * k;
        }
    }
    0
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_it() {
        assert_eq!(
            multiply_entries(&[1721, 979, 366, 299, 675, 1456]),
            241861950
        );
    }
}

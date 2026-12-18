fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let code = bathroom_code(&input);
    println!("{}", code);
    Ok(())
}

fn bathroom_code(input: &[&str]) -> String {
    let pad = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
    let mut code = String::new();
    let mut pos: (usize, usize) = (1, 1);
    for d in input {
        for v in d.chars() {
            match v {
                'U' => pos = (pos.0.saturating_sub(1), pos.1),
                'L' => pos = (pos.0, pos.1.saturating_sub(1)),
                'D' => pos = (pos.0.saturating_add(1).min(2), pos.1),
                'R' => pos = (pos.0, pos.1.saturating_add(1).min(2)),
                _ => panic!("what is that"),
            }
        }
        code = format!("{}{}", code, pad[pos.0][pos.1]);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = ["ULL", "RRDDD", "LURDL", "UUUUD"];
        assert_eq!(bathroom_code(&input), "1985");
    }
}

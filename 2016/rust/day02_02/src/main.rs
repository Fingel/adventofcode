fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let code = bathroom_code(&input);
    println!("{}", code);
    Ok(())
}

fn bathroom_code(input: &[&str]) -> String {
    let pad = [
        ["", "", "", "", "", "", ""],
        ["", "", "", "1", "", "", ""],
        ["", "", "2", "3", "4", "", ""],
        ["", "5", "6", "7", "8", "9", ""],
        ["", "", "A", "B", "C", "", ""],
        ["", "", "", "D", "", "", ""],
        ["", "", "", "", "", "", ""],
    ];
    let mut code = String::new();
    let mut pos: (i32, i32) = (3, 1);
    for d in input {
        for v in d.chars() {
            let new = match v {
                'U' => (-1, 0),
                'L' => (0, -1),
                'D' => (1, 0),
                'R' => (0, 1),
                _ => panic!("what is that"),
            };
            let new_pos = ((pos.0 + new.0).clamp(0, 6), (pos.1 + new.1).clamp(0, 6));
            if !pad[new_pos.0 as usize][new_pos.1 as usize].is_empty() {
                pos = new_pos;
            }
        }
        code = format!("{}{}", code, pad[pos.0 as usize][pos.1 as usize]);
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_it() {
        let input = ["ULL", "RRDDD", "LURDL", "UUUUD"];
        assert_eq!(bathroom_code(&input), "5DB3");
    }
}

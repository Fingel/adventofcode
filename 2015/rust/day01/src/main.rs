use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut floor = 0;
    contents.chars().for_each(|f| match f {
        '(' => floor += 1,
        ')' => floor -= 1,
        _ => {}
    });
    println!("{}", floor);

    Ok(())
}

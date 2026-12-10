use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut file = File::open("input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let frequency: i32 = contents.lines().filter_map(|f| f.parse::<i32>().ok()).sum();
    println!("{}", frequency);
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
}

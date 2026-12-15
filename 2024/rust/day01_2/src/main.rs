fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let input: Vec<&str> = contents.lines().collect();
    let result = calc_distance(&input);
    assert_eq!(result, 23384288);
    println!("{}", result);
    Ok(())
}

fn calc_distance(input: &[&str]) -> i32 {
    let mut arr_1: Vec<i32> = Vec::new();
    let mut arr_2: Vec<i32> = Vec::new();
    input.iter().for_each(|l| {
        let mut split = l.split_whitespace();
        arr_1.push(split.next().unwrap().parse::<i32>().unwrap());
        arr_2.push(split.next().unwrap().parse::<i32>().unwrap());
    });
    arr_1
        .iter()
        .map(|i| i * arr_2.iter().filter(|&p| p == i).count() as i32)
        .sum()
}

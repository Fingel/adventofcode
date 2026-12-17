fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let ids: Vec<i32> = contents.lines().flat_map(|id| id.parse()).collect();
    let mut highest_nums: Vec<i32> = vec![];
    for _ in 0..3 {
        let mut max_count = 0;
        let mut max_num = 0;
        for id in ids.as_slice() {
            let count = ids
                .iter()
                .filter(|n| **n == *id && !highest_nums.contains(n))
                .count();
            if count >= max_count {
                max_count = count;
                max_num = *id;
            }
        }
        highest_nums.push(max_num);
    }
    let solution = highest_nums
        .into_iter()
        .reduce(|acc, e| acc * e)
        .unwrap_or(0);
    assert_eq!(solution, 64195560);
    println!("{}", solution);
    Ok(())
}

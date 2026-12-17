fn main() -> std::io::Result<()> {
    let contents = std::fs::read_to_string("input.txt")?;
    let contents = contents.trim();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0;
    let mut current = 0;
    for c in contents.chars() {
        let index = waypoints.iter().position(|i| c == *i).unwrap();
        if distance == 0 {
            distance += index;
            current = index;
        } else {
            if current >= index {
                let remaining = waypoints[current..].len();
                distance += remaining + index;
            } else {
                distance += waypoints[current..index].len();
            }
            current = index;
        }
        println!(
            "c={}, index={}, distance={}, current={}",
            c, index, distance, current
        );
    }
    assert_eq!(distance, 3268);
    println!("distance: {}", distance);
    Ok(())
}

use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::BufRead;

fn solve(file_path: &str) -> io::Result<(i32, i32)> {
    let file = fs::File::open(file_path)?;
    let reader = io::BufReader::new(file);

    let mut freq: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let num: i32 = line.parse().unwrap();

        *freq.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<(i32, i32)> = freq.into_iter().collect();

    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let first: i32 = entries.iter().map(|(k, _)| k).take(3).product();
    let last: i32 = entries.iter().map(|(k, _)| k).rev().take(3).product();

    return Ok((first, last));
}

#[test]
fn test_solve() {
    assert_eq!(
        (0, 0),
        solve("assets/aoc26/day01/example.txt").unwrap()
    );
}

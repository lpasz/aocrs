use std::{cmp::Ordering, collections::HashSet, fs, io::Result};

use regex::Regex;

fn parse(file_path: &str) -> Result<(Vec<(i32, i32)>, Vec<Vec<i32>>)> {
    let content = fs::read_to_string(file_path)?;
    let content = content.trim();
    let lines: Vec<&str> = content.split("\n\n").collect();

    assert!(lines.len() == 2);

    let p1 = lines[0];
    let p2 = lines[1];

    let re = Regex::new(r"(\d+)\|(\d+)").unwrap();

    let values1: Vec<(i32, i32)> = re
        .captures_iter(&p1)
        .map(|c| c.extract())
        .map(|(_, [n1, n2])| {
            let v1 = n1.parse::<i32>().unwrap();
            let v2 = n2.parse::<i32>().unwrap();

            (v1, v2)
        })
        .collect();

    let values2: Vec<Vec<i32>> = p2
        .split("\n")
        .map(|line| {
            line.split(",")
                .map(|itm| itm.parse::<i32>().unwrap())
                .collect::<Vec<i32>>()
        })
        .collect();

    Ok((values1, values2))
}

fn valid(values1: &Vec<(i32, i32)>, value2: &Vec<i32>) -> bool {
    values1.iter().all(|(n1, n2)| {
        let option_index1 = value2.iter().position(|x| x == n1);
        let option_index2 = value2.iter().position(|x| x == n2);

        match (option_index1, option_index2) {
            (Some(idx1), Some(idx2)) => idx1 < idx2,
            _ => true,
        }
    })
}

fn middle(vec: &Vec<i32>) -> i32 {
    let mid = vec.len() / 2;
    vec[mid]
}

pub fn part1(file_path: &str) -> Result<i32> {
    let (values1, values2) = parse(file_path)?;
    let mut result = 0;

    for v2 in values2 {
        if valid(&values1, &v2) {
            result += middle(&v2);
        }
    }

    Ok(result)
}

#[test]
fn test_part1() {
    let example = part1("assets/aoc24/day05/example.txt");
    let input = part1("assets/aoc24/day05/input.txt");
    assert_eq!(example.unwrap(), 143);
    assert_eq!(input.unwrap(), 7365);
}

pub fn part2(file_path: &str) -> Result<i32> {
    let (values1, values2) = parse(file_path)?;
    let hash_set1: HashSet<_> = values1.clone().into_iter().collect();
    let mut result = 0;

    for mut v2 in values2 {
        if valid(&values1, &v2) {
            continue;
        }

        v2.sort_by(|a, b| {
            if hash_set1.contains(&(*a, *b)) {
                return Ordering::Less;
            } else if hash_set1.contains(&(*b, *a)) {
                return Ordering::Greater;
            } else {
                return Ordering::Equal;
            };
        });

        result += middle(&v2);
    }

    Ok(result)
}

#[test]
fn test_part2() {
    let example = part2("assets/aoc24/day05/example.txt");
    let input = part2("assets/aoc24/day05/input.txt");
    assert_eq!(example.unwrap(), 123);
    assert_eq!(input.unwrap(), 5770);
}

use std::collections::HashMap;
use std::io::Result;

use std::fs;
use std::io;
use std::io::BufRead;

pub fn matrix(file_path: &str) -> Result<Vec<Vec<char>>> {
    let file = fs::File::open(file_path)?;
    let reader = io::BufReader::new(file);

    let mut mtx = vec![];
    for line in reader.lines() {
        let line = line?;

        let v: Vec<char> = line.chars().collect();
        mtx.push(v);
    }

    Ok(mtx)
}

#[test]
fn test_matrix() {
    let mtx = matrix("assets/aoc24/day04/example.txt");
    println!("{:?}", mtx);
    let mtx = mtx.unwrap();
    let eq: Vec<Vec<char>> = vec![
        vec!['M', 'M', 'M', 'S', 'X', 'X', 'M', 'A', 'S', 'M'],
        vec!['M', 'S', 'A', 'M', 'X', 'M', 'S', 'M', 'S', 'A'],
        vec!['A', 'M', 'X', 'S', 'X', 'M', 'A', 'A', 'M', 'M'],
        vec!['M', 'S', 'A', 'M', 'A', 'S', 'M', 'S', 'M', 'X'],
        vec!['X', 'M', 'A', 'S', 'A', 'M', 'X', 'A', 'M', 'M'],
        vec!['X', 'X', 'A', 'M', 'M', 'X', 'X', 'A', 'M', 'A'],
        vec!['S', 'M', 'S', 'M', 'S', 'A', 'S', 'X', 'S', 'S'],
        vec!['S', 'A', 'X', 'A', 'M', 'A', 'S', 'A', 'A', 'A'],
        vec!['M', 'A', 'M', 'M', 'M', 'X', 'M', 'M', 'M', 'M'],
        vec!['M', 'X', 'M', 'X', 'A', 'X', 'M', 'A', 'S', 'X'],
    ];
    assert_eq!(mtx, eq);
}

pub fn up((x, y): (usize, usize)) -> Option<(usize, usize)> {
    y.checked_sub(1).map(|new_y| (x, new_y))
}

pub fn down((x, y): (usize, usize)) -> Option<(usize, usize)> {
    Some((x, y + 1))
}

pub fn left((x, y): (usize, usize)) -> Option<(usize, usize)> {
    x.checked_sub(1).map(|new_x| (new_x, y))
}

pub fn right((x, y): (usize, usize)) -> Option<(usize, usize)> {
    Some((x + 1, y))
}

pub fn around(point: (usize, usize)) -> impl Iterator<Item = (usize, usize)> {
    [
        up(point),
        down(point),
        left(point),
        right(point),
        up(point).and_then(left),
        up(point).and_then(right),
        down(point).and_then(left),
        down(point).and_then(right),
    ]
    .into_iter()
    .flatten()
}

pub fn transpose<T: Clone>(matrix: Vec<Vec<T>>) -> Vec<Vec<T>> {
    let col_count = matrix[0].len();
    (0..col_count)
        .map(|i| matrix.iter().map(|row| row[i].clone()).collect())
        .collect()
}
pub fn from_digits(digits: Vec<u32>) -> u128 {
    digits.into_iter().fold(0, |num, d| num * 10 + d as u128)
}

pub fn to_matrix(input: &str) -> HashMap<(usize, usize), char> {
    to_matrix_remaped(input, |c| c)
}

pub fn to_matrix_remaped<T>(
    input: &str,
    mut f: impl FnMut(char) -> T,
) -> HashMap<(usize, usize), T> {
    let mut matrix: HashMap<(usize, usize), T> = HashMap::new();

    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            matrix.insert((col, row), f(ch));
        }
    }
    matrix
}

use std::{char, collections::HashSet, io::Result};

use crate::core::matrix;

pub fn part1(file_path: &str) -> Result<usize> {
    let mut mtx = matrix(file_path)?;
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    if let Some((x, y)) = get_guard_position(&mtx) {
        let mut x = x;
        let mut y = y;
        let mut dir = mtx[x][y];
        mtx[x][y] = '.';
        loop {
            if let Some(_c) = get_mtx(&mtx, x, y) {
                if let Some((nx, ny)) = move_next(dir, (x, y)) {
                    visited.insert((x, y));
                    match get_mtx(&mtx, nx, ny) {
                        Some('#') => {
                            x = x;
                            y = y;
                            dir = turn(dir).expect("to be dir");
                        }
                        Some('.') => {
                            println!("{} {} {}", nx, ny, dir);
                            x = nx;
                            y = ny;
                            dir = dir;
                        }
                        Some(_) => {}
                        None => break,
                    }
                }
            }
        }
    }

    Ok(visited.len())
}

fn get_mtx(mtx: &Vec<Vec<char>>, x: usize, y: usize) -> Option<char> {
    if let Some(line) = mtx.get(x) {
        if let Some(itm) = line.get(y) {
            Some(*itm)
        } else {
            None
        }
    } else {
        None
    }
}

fn turn(c: char) -> Option<char> {
    match c {
        '^' => Some('>'),
        '>' => Some('v'),
        'v' => Some('<'),
        '<' => Some('^'),
        _ => None,
    }
}

fn move_next(c: char, (x, y): (usize, usize)) -> Option<(usize, usize)> {
    match c {
        '^' => Some((x - 1, y)),
        '>' => Some((x, y + 1)),
        '<' => Some((x, y - 1)),
        'v' => Some((x + 1, y)),
        _ => None,
    }
}

fn get_guard_position(mtx: &Vec<Vec<char>>) -> Option<(usize, usize)> {
    for (idx, line) in mtx.iter().enumerate() {
        for (idy, itm) in line.iter().enumerate() {
            if *itm == '^' || *itm == '<' || *itm == '>' || *itm == 'v' {
                return Some((idx, idy));
            }
        }
    }

    return None;
}

#[test]
fn test_part1() {
    let example = part1("assets/aoc24/day06/example.txt");
    assert_eq!(example.unwrap(), 41);
    let input = part1("assets/aoc24/day06/input.txt");
    assert_eq!(input.unwrap(), 5131);
}

pub fn part2(file_path: &str) -> Result<usize> {
    let mut mtx = matrix(file_path)?;
    let mut visited: HashSet<(usize, usize)> = HashSet::new();

    if let Some((x, y)) = get_guard_position(&mtx) {
        let mut x = x;
        let mut y = y;
        let mut dir = mtx[x][y];
        mtx[x][y] = '.';
        loop {
            if let Some(_c) = get_mtx(&mtx, x, y) {
                if let Some((nx, ny)) = move_next(dir, (x, y)) {
                    visited.insert((x, y, dir));
                    match get_mtx(&mtx, nx, ny) {
                        Some('#') => {
                            x = x;
                            y = y;
                            dir = turn(dir).expect("to be dir");
                        }
                        Some('.') => {
                            println!("{} {} {}", nx, ny, dir);
                            x = nx;
                            y = ny;
                            dir = dir;
                        }
                        Some(_) => {}
                        None => break,
                    }
                }
            }
        }
    }

    Ok(visited.len())
}

#[test]
fn test_part2() {
    let example = part2("assets/aoc24/day05/example.txt");
    //     let input = part2("assets/aoc24/day05/input.txt");
    assert_eq!(example.unwrap(), 6);
    //     assert_eq!(input.unwrap(), 1784);
}

use std::fs;

use char_enum_impl::{char_enum, data_enum};

#[allow(dead_code)]
fn example0() -> String {
    "obbvb".to_owned()
}

#[allow(dead_code)]
fn example1() -> String {
    "roygbv".to_owned()
}

#[allow(dead_code)]
fn example2() -> String {
    "vbgyor".to_owned()
}

#[allow(dead_code)]
fn example3() -> String {
    "vvvvvv".to_owned()
}

#[allow(dead_code)]
fn example_p2() -> Vec<(&'static str, usize)> {
    vec![
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ]
}

const PART2: bool = true;

fn main() {
    println!("AOC 2026 Day 02");

    let contents = fs::read_to_string("src/bin/day02/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example0()), 16);
    assert_eq!(part1(&example1()), 11);
    assert_eq!(part1(&example2()), 30);
    assert_eq!(part1(&example3()), 35);
}

#[test]
fn test_p2() {
    if PART2 {
        for (data, expected) in example_p2() {
            assert_eq!(part2(data), expected);
        }
    }
}

#[char_enum]
#[data_enum[usize]]
enum Color {
    Red = ('r', 0),
    Orange = ('o', 1),
    Yellow = ('y', 2),
    Green = ('g', 3),
    Blue = ('b', 4),
    Violet = ('v', 5),
}

fn dist_from_to(current: Color, goal: Color) -> usize {
    let dist = (goal.value() + 6 - current.value()) % 6;
    if dist == 0 { 6 } else { dist }
}

struct Program(Vec<Color>);

impl Program {
    fn parse(input: &str) -> Self {
        Self(input.chars().map(Color::decode).collect())
    }
}

fn part1(data: &str) -> usize {
    let program = Program::parse(data);
    let mut current = Color::Red;
    let mut total = 0;

    for goal in program.0 {
        total += dist_from_to(current, goal);
        current = goal;
    }

    total
}

fn part2(data: &str) -> usize {
    let mut program = Program::parse(data);
    let mut current = Color::Red;
    let mut total = 0;

    while let Some((best_idx, _)) = program
        .0
        .iter()
        .enumerate()
        .max_by_key(|(_, goal)| dist_from_to(current, **goal))
    {
        let goal = program.0.remove(best_idx);
        total += dist_from_to(current, goal);
        current = goal;
    }

    total
}

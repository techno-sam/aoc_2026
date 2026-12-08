use std::fs;

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete,
    sequence::{preceded, separated_pair},
};
use utils::parse_complete;

#[allow(dead_code)]
fn example() -> String {
    "
Seed: abcde
Password start: 60
Password length: 8
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = false;

fn main() {
    println!("AOC 2026 Day 08");

    let contents = fs::read_to_string("src/bin/day08/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example()), "dceacbed");
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example()), 42);
    }
}

struct Params {
    seed: String,
    start: usize,
    length: usize,
}

impl Params {
    fn parse(input: &str) -> IResult<&str, Self> {
        separated_pair(
            preceded(tag("Seed: "), complete::alpha1::<&str, _>),
            complete::newline,
            separated_pair(
                preceded(tag("Password start: "), complete::usize),
                complete::newline,
                preceded(tag("Password length: "), complete::usize),
            ),
        )
        .map(|(seed, (start, length))| Self {
            seed: seed.to_string(),
            start,
            length,
        })
        .parse(input)
    }
}

fn part1(data: &str) -> String {
    let Params {
        seed,
        start,
        length,
    } = parse_complete(&mut Params::parse, data);
    let start = start - 1;
    let needed_length = start + length;

    let mut pw = seed;
    let mut add_start = 0;
    let mut add_len = 1;
    while pw.len() < needed_length {
        let to_add: String = pw[add_start..][..add_len].chars().rev().collect();
        pw += &to_add;
        add_start += 1;
        add_len += 1;
    }

    pw[start..][..length].to_owned()
}

fn part2(data: &str) -> usize {
    todo!();
}

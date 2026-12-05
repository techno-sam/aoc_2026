use std::{collections::HashSet, fs};

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, space1},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use utils::parse_complete;

#[allow(dead_code)]
fn example() -> String {
    "
[9] [*9] [/2] [1->9] [oct] [bksp]
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = true;

fn main() {
    println!("AOC 2026 Day 05");

    let contents = fs::read_to_string("src/bin/day05/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_buttons() {
    assert_eq!(Button::Append(23).apply(1), 123);
    assert_eq!(Button::Append(6).apply(45), 456);
    assert_eq!(Button::Replace(1, 8).apply(101), 808);
    assert_eq!(Button::Octal.apply(123), 173);
    assert_eq!(Button::Backspace.apply(26), 2);
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example()), 4268);
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example()), 35332647);
    }
}

enum Button {
    /// [A]
    Append(usize),
    /// [*A]
    Multiply(usize),
    /// [/A]
    Divide(usize),
    /// [A->B]
    Replace(usize, usize),
    /// [oct]
    Octal,
    /// [bksp]
    Backspace,
}

impl Button {
    fn apply(&self, mut val: usize) -> usize {
        match self {
            Button::Append(suffix) => {
                let mut s = *suffix;
                while s > 0 {
                    val *= 10;
                    s /= 10;
                }
                val += suffix;
            }
            Button::Multiply(m) => val *= m,
            Button::Divide(d) => val /= d,
            Button::Replace(f, t) => {
                let f = f.to_string();
                let t = t.to_string();
                val = val.to_string().replace(&f, &t).parse().unwrap()
            }
            Button::Octal => val = format!("{val:o}").parse().unwrap(),
            Button::Backspace => val /= 10,
        }
        val
    }

    /// variant of [`Self::apply`] that doesn't exceed 4 digits
    fn apply2(&self, val: usize) -> usize {
        let new = self.apply(val);
        if new > 9999 {
            val
        } else {
            new
        }
    }
}

impl Button {
    fn parse(input: &str) -> IResult<&str, Self> {
        let inner = nom::branch::alt((
            tag("oct").map(|_| Self::Octal),
            tag("bksp").map(|_| Self::Backspace),
            preceded(complete::char('*'), complete::usize).map(Self::Multiply),
            preceded(complete::char('/'), complete::usize).map(Self::Divide),
            separated_pair(complete::usize, tag("->"), complete::usize)
                .map(|(f, t)| Self::Replace(f, t)),
            complete::usize.map(Self::Append),
        ));
        delimited(complete::char('['), inner, complete::char(']')).parse(input)
    }
}

fn produce(start: usize, times_left: usize, buttons: &[Button], reached: &mut HashSet<usize>) {
    reached.insert(start);
    if times_left > 0 {
        for button in buttons {
            produce(button.apply(start), times_left - 1, buttons, reached);
        }
    }
}

fn part1(data: &str) -> usize {
    let buttons = parse_complete(&mut separated_list1(space1, Button::parse), data);
    let mut reached = HashSet::new();
    produce(0, 3, &buttons, &mut reached);
    reached.iter().sum()
}

fn produce2(start: usize, buttons: &[Button], reached: &mut HashSet<usize>) {
    if !reached.insert(start) {
        // don't run again for already-handled values
        return;
    }

    for button in buttons {
        produce2(button.apply2(start), buttons, reached);
    }
}

fn part2(data: &str) -> usize {
    let buttons = parse_complete(&mut separated_list1(space1, Button::parse), data);
    let mut reached = HashSet::new();
    produce2(0, &buttons, &mut reached);
    reached.iter().sum()
}

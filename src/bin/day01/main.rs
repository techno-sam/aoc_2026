use std::{collections::HashMap, fs};

#[allow(dead_code)]
fn example() -> String {
    "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = true;

fn main() {
    println!("AOC 2026 Day 01");

    let contents = fs::read_to_string("src/bin/day01/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example()), 186276);
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example()), 193050);
    }
}

fn part1(data: &str) -> usize {
    let ids = data.lines().map(|v| v.parse::<usize>().unwrap());

    let mut count = HashMap::new();
    for id in ids {
        count.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut most = count.iter().collect::<Vec<_>>();
    most.sort_unstable_by_key(|(_, count)| -**count);

    most.into_iter().map(|(v, _)| *v).take(3).product()
}

fn part2(data: &str) -> usize {
    let ids = data.lines().map(|v| v.parse::<usize>().unwrap());

    let mut count = HashMap::new();
    for id in ids {
        count.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut most = count.iter().collect::<Vec<_>>();
    most.sort_unstable_by_key(|(_, count)| **count);

    most.into_iter().map(|(v, _)| *v).take(3).product()
}

use std::fs;

use char_enum_impl::char_enum;

#[allow(dead_code)]
fn examples_one() -> Vec<String> {
    "
#...#
.....
.....
.....
#...#

.#..#
.....
.....
.#..#
.....

.....
.....
.##..
.##..
.....

#.###
.##.#
##.##
.#.#.
.##.#
"
    .trim_matches('\n')
    .split("\n\n")
    .map(|v| v.trim_matches('\n').to_owned())
    .collect()
}

#[allow(dead_code)]
fn examples_two() -> Vec<String> {
    "
#..#
.##.
.##.
#..#

#...#
.....
..#.#
.....
#.#.#

#...#..
.......
..#...#
.......
#...#..
.......
..#...#

.##..
.##.#
.....
#.##.
..##.
"
    .trim_matches('\n')
    .split("\n\n")
    .map(|v| v.trim_matches('\n').to_owned())
    .collect()
}

#[allow(dead_code)]
fn example_five() -> String {
    "
#.#.#
.....
#.#.#
.....
#.#.#
"
    .trim_matches('\n')
    .to_owned()
}

#[allow(dead_code)]
fn example_thirty() -> String {
    "
#####
#####
#####
#####
#####
"
    .trim_matches('\n')
    .to_owned()
}

#[allow(dead_code)]
fn examples_2_one() -> Vec<String> {
    "
#...#
.....
.....
.....
#...#

.#...
....#
.....
#....
...#.

..#..
.....
#...#
.....
..#..

....#..
.......
#......
.......
......#
.......
..#....
"
    .trim_matches('\n')
    .split("\n\n")
    .map(|v| v.trim_matches('\n').to_owned())
    .collect()
}

#[allow(dead_code)]
fn examples_2_six() -> Vec<String> {
    "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#

..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
    .trim_matches('\n')
    .split("\n\n")
    .map(|v| v.trim_matches('\n').to_owned())
    .collect()
}

#[allow(dead_code)]
fn example_2_five() -> String {
    "
#.###
.##.#
##.##
.#.#.
.##.#
"
    .trim_matches('\n')
    .to_owned()
}

#[allow(dead_code)]
fn example_2_196() -> String {
    "
#######
#######
#######
#######
#######
#######
#######
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = true;

fn main() {
    println!("AOC 2026 Day 03");

    let contents = fs::read_to_string("src/bin/day03/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    for example in examples_one() {
        assert_eq!(part1(&example), 1);
    }
    for example in examples_two() {
        assert_eq!(part1(&example), 2);
    }
    assert_eq!(part1(&example_five()), 5);
    assert_eq!(part1(&example_thirty()), 30);
}

#[test]
fn test_p2() {
    if PART2 {
        for example in examples_2_one() {
            assert_eq!(part2(&example), 1);
        }
        for example in examples_2_six() {
            assert_eq!(part2(&example), 6);
        }
        assert_eq!(part2(&example_2_five()), 5);
        assert_eq!(part2(&example_2_196()), 196);
    }
}

#[char_enum]
enum Tile {
    Tree = '#',
    Ground = '.',
}

fn part1(data: &str) -> usize {
    let grid: Vec<Vec<Tile>> = data
        .split('\n')
        .map(|v| v.chars().map(Tile::decode).collect())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut total = 0;

    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            if grid[r][c] != Tile::Tree {
                continue;
            }

            for offset in 1..(rows - r).min(cols - c) {
                if grid[r + offset][c] == Tile::Tree
                    && grid[r][c + offset] == Tile::Tree
                    && grid[r + offset][c + offset] == Tile::Tree
                {
                    total += 1;
                }
            }
        }
    }

    total
}

fn part2(data: &str) -> usize {
    let grid: Vec<Vec<Tile>> = data
        .split('\n')
        .map(|v| v.chars().map(Tile::decode).collect())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut total = 0;

    for r in 0..(rows - 1) {
        for c in 0..(cols - 1) {
            for offset in 1..(rows - r).min(cols - c) {
                for rot in 0..offset {
                    if grid[r][c + rot] == Tile::Tree
                        && grid[r + offset - rot][c] == Tile::Tree
                        && grid[r + rot][c + offset] == Tile::Tree
                        && grid[r + offset][c + offset - rot] == Tile::Tree
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    total
}

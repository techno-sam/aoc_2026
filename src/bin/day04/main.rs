use std::{fmt, fs};

use char_enum_impl::char_enum;

#[allow(dead_code)]
fn example() -> String {
    "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"
    .trim_matches('\n')
    .to_owned()
}

#[allow(dead_code)]
fn example_results() -> Vec<usize> {
    vec![3, 2, 5, 4, 1, 1]
}

#[allow(dead_code)]
fn example2() -> String {
    "
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = true;

fn main() {
    println!("AOC 2026 Day 04");

    let contents = fs::read_to_string("src/bin/day04/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    use std::iter::zip;

    for (line, result) in zip(example().split('\n'), example_results()) {
        assert_eq!(part1(line), result);
    }
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example2()), 16);
    }
}

#[char_enum]
enum Color {
    Red = 'r',
    Orange = 'o',
    Yellow = 'y',
    Green = 'g',
    Blue = 'b',
    Violet = 'v',
}

#[derive(Clone)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn parse(input: &str) -> Self {
        Self(
            input
                .chars()
                .map(Color::try_decode)
                .map(Result::ok)
                .collect(),
        )
    }

    fn reduce_simple(&mut self) {
        let orig = self.clone();
        //println!("simple reduction of {self:?}");

        let mut needed = 1;
        let mut probe = 1;

        while probe < self.0.len() {
            // index relative to the generator sequence
            let i_rel = probe % needed;

            match (self.0[probe], self.0[i_rel]) {
                // this position accepts anything, who cares
                (None, _) => {}

                // this position needs something that can be provided
                (Some(need), None) => {
                    self.0[i_rel] = Some(need);
                }

                // this position is happy
                (Some(need), Some(has)) if need == has => {}

                (Some(_need), Some(_has)) => {
                    // if the generator won't produce us, we need to extend the generator.
                    // this might ruin previously-happily-generated sections, so we must
                    // start probing again from the end of the generator
                    // we also need to restore any wildcards we filled in
                    needed += 1;
                    probe = needed;
                    *self = orig.clone();
                    continue;
                }
            }

            probe += 1;
        }

        //dbg!(needed);

        while self.0.len() > needed {
            self.0.pop();
        }

        //dbg!(self);
    }
}

impl fmt::Debug for Barcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in &self.0 {
            match c {
                Some(c) => write!(f, "{}", c.encode())?,
                None => write!(f, "?")?,
            }
        }
        Ok(())
    }
}

fn part1_partial(line: &str) -> usize {
    let mut b = Barcode::parse(line);

    b.reduce_simple();

    b.0.len()
}

fn part1(data: &str) -> usize {
    data.split('\n').map(part1_partial).sum()
}

fn part2(data: &str) -> usize {
    let mut b = Barcode::parse(&data.replace('\n', ""));

    b.reduce_simple();

    b.0.len()
}

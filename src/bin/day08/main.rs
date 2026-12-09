use std::fs;

use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete,
    sequence::{preceded, separated_pair},
};
use utils::{Color, StyledChar, parse_complete};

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

const PART2: bool = true;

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
        assert_eq!(part2(&example()), "edebcaac");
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

fn part2(data: &str) -> String {
    let Params {
        seed,
        start,
        length,
    } = parse_complete(&mut Params::parse, data);
    let seed_len = seed.len();
    let start = start - 1 + 100000000000000;
    let needed_length = start + length;

    // doing this naively like part1 would take 100TB memory
    // instead we'll trace backwards to see where each character
    // in the result came from
    //
    // after a block of length k has been added, p.len == seed.len + (k)*(k+1)/2
    //
    // 0 = k*k + k - i*2
    //
    // a = 1, b = 1, c = -2i
    //
    // k = (-1 ± sqrt(1 - 4*1*-2i)) / 2
    // k = (-1 ± sqrt(1 + 8*i)) / 2
    // % we know that k must be positive, so:
    // k(i) = (sqrt(1 + 8*i) - 1) / 2
    // where i = p.len - seed.len
    //
    // a character with index j (in this case, i = j + 1 - seed.len)
    // is situated in block K=ceil(k(i))
    // we know that block K consists of K characters copied in reverse from source index K-1
    // the source of K's last char is thus pw[K-1], while the source K's 1st char is pw[2*K-2]
    // the dest index of the last char of K is of course E = (seed.len + (K)*(K+1)/2 - 1)
    // the source of pw[j] is thus pw[K-1 + E-j]

    let prev_j = |j: usize| -> usize {
        let i = j + 1 - seed_len;
        let k = (((1. + 8. * (i as f64)).sqrt() - 1.) / 2.).ceil() as usize;
        let e = seed_len + k * (k + 1) / 2 - 1;
        k - 1 + e - j
    };

    let orig_j = |j: usize| -> usize {
        let mut j = j;
        while j >= seed_len {
            j = prev_j(j);
        }
        j
    };

    if cfg!(test) {
        if seed_len == 5 {
            assert_eq!(1, prev_j(7));
            assert_eq!(2, prev_j(6));
            assert_eq!(5, prev_j(12));
            assert_eq!(0, orig_j(12));
        }

        macro_rules! cat_col {
            ($col:ident) => {{
                let catppuccin::Rgb { r, g, b } = catppuccin::PALETTE.mocha.colors.$col.rgb;
                (r, g, b).into()
            }};
        }

        let colors: Vec<Color> = vec![
            cat_col!(red),
            cat_col!(peach),
            cat_col!(yellow),
            cat_col!(green),
            cat_col!(blue),
        ];

        for c in seed.chars() {
            let i = (c as u8 - b'a') as usize;
            print!("{}", StyledChar::of(c).fg(colors[i]));
        }

        let mut pw = seed.clone();
        let mut add_start = 0;
        let mut add_len = 1;
        while pw.len() < needed_length {
            let to_add: String = pw[add_start..][..add_len].chars().rev().collect();

            print!(" ");
            for c in to_add.chars() {
                let i = (c as u8 - b'a') as usize;
                print!("{}", StyledChar::of(c).fg(colors[i]));
            }

            //println!("{add_start} {}", pw.len() - seed_len + 1);

            pw += &to_add;
            add_start += 1;
            add_len += 1;

            if add_start >= 10 {
                println!("\n\n");
                for c in pw.chars() {
                    let i = (c as u8 - b'a') as usize;
                    print!("{}", StyledChar::of(c).fg(colors[i]));
                }
                println!();

                break;
            }
        }
    }

    /*for j in start..start + length {
        let j = orig_j(j);
        let c = (b'a' + (j as u8)) as char;
        println!("{}", c);
    }*/

    (start..start + length)
        .map(orig_j)
        .map(|j| seed.chars().nth(j).unwrap())
        .collect()
}

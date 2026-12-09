use std::{
    fmt::{self, Write},
    fs,
    ops::{Index, IndexMut, Neg},
};

use char_enum_impl::{char_enum, data_enum};
use utils::Point;

macro_rules! pt {
    ($x:expr, $y:expr) => {
        Point { x: $x, y: $y }
    };
}

#[allow(dead_code)]
fn example() -> String {
    "
...#..
......
F...F.
L..7..
......
...#..
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = false;

fn main() {
    println!("AOC 2026 Day 09");

    let contents = fs::read_to_string("src/bin/day09/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_print_time() {
    assert_eq!(Board::parse("|").print_time(), 2, "base time |");
    assert_eq!(Board::parse("-").print_time(), 3, "base time -");
    assert_eq!(Board::parse("F").print_time(), 5, "base time F");
    assert_eq!(Board::parse("7").print_time(), 7, "base time 7");
    assert_eq!(Board::parse("L").print_time(), 11, "base time L");
    assert_eq!(Board::parse("J").print_time(), 13, "base time J");
    assert_eq!(
        Board::parse(
            "
F-7
|#|
L-J
"
            .trim_matches('\n')
        )
        .print_time(),
        50104
    )
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example()), 290521);
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example()), 42);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[data_enum[u8]]
enum Dir {
    Up = 0b0001,
    Right = 0b0010,
    Down = 0b0100,
    Left = 0b1000,
}

impl Dir {
    fn all() -> impl Iterator<Item = Self> {
        vec![Self::Up, Self::Right, Self::Down, Self::Left].into_iter()
    }

    fn offset(self) -> Point<isize> {
        match self {
            Dir::Up => pt!(0, -1),
            Dir::Right => pt!(1, 0),
            Dir::Down => pt!(0, 1),
            Dir::Left => pt!(-1, 0),
        }
    }
}

impl Neg for Dir {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Dir::Up => Dir::Down,
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
        }
    }
}

#[char_enum]
enum Trace {
    Obstruction = '#',
    Vertical = '|',
    Horizontal = '-',
    BelowRight = 'F',
    BelowLeft = '7',
    AboveRight = 'L',
    AboveLeft = 'J',
}

impl Trace {
    fn connections(self) -> Option<(Dir, Dir)> {
        match self {
            Trace::Obstruction => None,
            Trace::Vertical => Some((Dir::Up, Dir::Down)),
            Trace::Horizontal => Some((Dir::Left, Dir::Right)),
            Trace::BelowRight => Some((Dir::Down, Dir::Right)),
            Trace::BelowLeft => Some((Dir::Down, Dir::Left)),
            Trace::AboveRight => Some((Dir::Up, Dir::Right)),
            Trace::AboveLeft => Some((Dir::Up, Dir::Left)),
        }
    }

    fn conmask(self) -> u8 {
        match self.connections() {
            Some((a, b)) => a.value() | b.value(),
            None => 0,
        }
    }

    fn from_mask(mask: u8) -> Option<Self> {
        match mask {
            0b0000 => Some(Self::Obstruction),
            0b0101 => Some(Self::Vertical),
            0b1010 => Some(Self::Horizontal),
            0b0011 => Some(Self::AboveRight),
            0b1100 => Some(Self::BelowLeft),
            0b1001 => Some(Self::AboveLeft),
            0b0110 => Some(Self::BelowRight),
            _ => None,
        }
    }

    fn print_time(self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BelowRight => 5,
            Trace::BelowLeft => 7,
            Trace::AboveRight => 11,
            Trace::AboveLeft => 13,
        }
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = if f.alternate() {
            self.encode()
        } else {
            match self {
                Trace::Obstruction => '#',
                Trace::Vertical => '│',
                Trace::Horizontal => '─',
                Trace::BelowRight => '┌',
                Trace::BelowLeft => '┐',
                Trace::AboveRight => '└',
                Trace::AboveLeft => '┘',
            }
        };
        f.write_char(c)
    }
}

struct Board {
    data: Box<[Option<Trace>]>,
    rows: usize,
    cols: usize,
}

impl Board {
    fn parse(input: &str) -> Self {
        let lines: Vec<_> = input.split('\n').filter(|l| !l.is_empty()).collect();
        let rows = lines.len();
        let cols = lines[0].len();
        let data = Box::from_iter(lines.into_iter().flat_map(|l| {
            l.chars().map(|c| match c {
                '.' => None,
                c => Some(Trace::decode(c)),
            })
        }));

        Self { data, rows, cols }
    }

    /// Fill in every fully-constrained trace
    /// Return: whether anything was changed
    fn step_traces(&mut self) -> bool {
        let mut any = false;

        for row in 0..self.rows {
            for col in 0..self.cols {
                let p = pt!(col as isize, row as isize);
                if self[p].is_some() {
                    continue;
                }

                let constraints: Vec<_> = Dir::all()
                    .map(|d| {
                        (
                            d,
                            self[p + d.offset()].map(|t| t.conmask() & (-d).value() != 0),
                        )
                    })
                    .collect();

                let constrained_false: Vec<_> = constraints
                    .iter()
                    .filter(|(_, o)| *o == Some(false))
                    .map(|(d, _)| *d)
                    .collect();

                if constrained_false.len() == 2 {
                    let mask = constrained_false
                        .into_iter()
                        .map(|d| d.value())
                        .fold(0, |acc, e| acc | e);
                    let mask = 0b1111 ^ mask;
                    self[pt!(col, row)] = Some(Trace::from_mask(mask).unwrap());
                    any = true;
                    continue;
                }

                let constrained_true: Vec<_> = constraints
                    .iter()
                    .filter(|(_, o)| *o == Some(true))
                    .map(|(d, _)| *d)
                    .collect();

                if constrained_true.len() == 2 {
                    let mask = constrained_true
                        .into_iter()
                        .map(|d| d.value())
                        .fold(0, |acc, e| acc | e);
                    self[pt!(col, row)] = Some(Trace::from_mask(mask).unwrap());
                    any = true;
                    continue;
                }
            }
        }

        any
    }

    fn fill_traces(&mut self) {
        while self.step_traces() {}
    }

    fn print_time(&self) -> usize {
        let mut total = 0;

        for row in 0..self.rows {
            for col in 0..self.cols {
                let Some(t) = self[pt!(col, row)] else {
                    continue;
                };

                let factor = 1 + row + 1000 * col;
                total += t.print_time() * factor;
            }
        }

        total
    }
}

impl Index<Point<usize>> for Board {
    type Output = Option<Trace>;

    fn index(&self, index: Point<usize>) -> &Self::Output {
        assert!(index.x < self.cols);
        assert!(index.y < self.rows);
        &self.data[index.y * self.cols + index.x]
    }
}

impl IndexMut<Point<usize>> for Board {
    fn index_mut(&mut self, index: Point<usize>) -> &mut Self::Output {
        assert!(index.x < self.cols);
        assert!(index.y < self.rows);
        &mut self.data[index.y * self.cols + index.x]
    }
}

impl Index<Point<isize>> for Board {
    type Output = Option<Trace>;

    fn index(&self, index: Point<isize>) -> &Self::Output {
        static EDGE_BARRIER: Option<Trace> = Some(Trace::Obstruction);

        if index.x < 0
            || index.y < 0
            || index.x as usize >= self.cols
            || index.y as usize >= self.rows
        {
            &EDGE_BARRIER
        } else {
            &self[pt!(index.x as usize, index.y as usize)]
        }
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !f.alternate() {
            for _ in 0..self.cols + 2 {
                f.write_char('░')?;
            }
            f.write_char('\n')?;
        }
        for row in 0..self.rows {
            if !f.alternate() {
                f.write_char('░')?;
            }
            for col in 0..self.cols {
                match self[pt!(col, row)] {
                    Some(t) if f.alternate() => write!(f, "{:#}", t),
                    Some(t) => write!(f, "{}", t),
                    None if f.alternate() => f.write_char('.'),
                    None => f.write_char('·'),
                }?
            }
            if !f.alternate() {
                f.write_char('░')?;
            }
            f.write_char('\n')?;
        }
        if !f.alternate() {
            for _ in 0..self.cols + 2 {
                f.write_char('░')?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    }
}

fn part1(data: &str) -> usize {
    let mut board = Board::parse(data);

    /*[bench exclude]*/
    {
        println!("{}", board);
    }

    board.fill_traces();

    /*[bench exclude]*/
    {
        println!("{}", board);
    }

    board.print_time()
}

fn part2(data: &str) -> usize {
    todo!();
}

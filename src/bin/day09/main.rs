use std::{
    collections::VecDeque,
    fmt::{self, Write},
    fs,
    ops::{Index, IndexMut, Neg},
};

use char_enum_impl::{char_enum, data_enum};
use utils::{Color, Point, RESET, fg_string};

macro_rules! pt {
    ($x:expr, $y:expr) => {
        Point { x: $x, y: $y }
    };

    ($p:expr => $t:ty) => {{
        let p = $p;
        Point {
            x: p.x as $t,
            y: p.y as $t,
        }
    }};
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

#[allow(dead_code)]
fn example_large() -> String {
    "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = true;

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
        assert_eq!(part2(&example()), 662985);
    }
}

#[test]
fn test_p2_large() {
    if PART2 {
        assert_eq!(part2(&example_large()), 2663193);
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

    fn shift(self, p: Point<usize>) -> Point<usize> {
        let p = pt!(p.x as isize, p.y as isize);
        let p = p + self.offset();
        pt!(p.x as usize, p.y as usize)
    }

    fn vec_to_mask(v: &[Self]) -> u8 {
        v.iter().map(|v| v.value()).fold(0, |acc, e| acc | e)
    }

    fn mask_to_vec(mask: u8) -> Vec<Self> {
        Self::all().filter(|v| v.value() & mask != 0).collect()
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
    groups: Box<[Option<usize>]>,
    next_group: usize,
    rows: usize,
    cols: usize,
}

struct GroupRef<'a> {
    groups: &'a [Option<usize>],
    rows: usize,
    cols: usize,
}

struct GroupRefMut<'a> {
    groups: &'a mut [Option<usize>],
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

        let groups = Box::from_iter(std::iter::repeat_n(None, rows * cols));

        Self {
            data,
            groups,
            next_group: 0,
            rows,
            cols,
        }
    }

    fn groups(&self) -> GroupRef<'_> {
        GroupRef {
            groups: &self.groups,
            rows: self.rows,
            cols: self.cols,
        }
    }

    fn groups_mut(&mut self) -> GroupRefMut<'_> {
        GroupRefMut {
            groups: &mut self.groups,
            rows: self.rows,
            cols: self.cols,
        }
    }

    fn forced_connected(&self, p: Point<usize>) -> Vec<Dir> {
        let p = pt!(p => isize);
        Dir::all()
            .filter(|d| {
                self[p + d.offset()].map(|t| t.conmask() & (-*d).value() != 0) == Some(true)
            })
            .collect()
    }

    fn forced_disconnected(&self, p: Point<usize>) -> Vec<Dir> {
        let p = pt!(p => isize);
        Dir::all()
            .filter(|d| {
                self[p + d.offset()].map(|t| t.conmask() & (-*d).value() != 0) == Some(false)
            })
            .collect()
    }

    /// Fill in every fully-constrained trace
    /// Return: whether anything was changed
    fn step_traces(&mut self) -> bool {
        let mut any = false;

        for row in 0..self.rows {
            for col in 0..self.cols {
                let p = pt!(col, row);
                if self[p].is_some() {
                    continue;
                }

                let constrained_false = self.forced_disconnected(p);
                if constrained_false.len() == 2 {
                    let mask = Dir::vec_to_mask(&constrained_false);
                    let mask = 0b1111 ^ mask;
                    self[p] = Some(Trace::from_mask(mask).unwrap());
                    any = true;
                    continue;
                }

                let constrained_true = self.forced_connected(p);
                if constrained_true.len() == 2 {
                    let mask = Dir::vec_to_mask(&constrained_true);
                    self[p] = Some(Trace::from_mask(mask).unwrap());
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

    fn flood_group(&mut self, group: usize, start: Point<usize>) {
        let mut frontier = VecDeque::new();
        frontier.push_back(start);

        let mut first = true;
        while let Some(p) = frontier.pop_front() {
            if !first && self.groups()[p] == Some(group) {
                continue;
            }
            first = false;

            let Some((da, db)) = self[p].and_then(|t| t.connections()) else {
                continue;
            };
            self.groups_mut()[p] = Some(group);
            frontier.push_back(da.shift(p));
            frontier.push_back(db.shift(p));
        }
    }

    fn assign_groups(&mut self) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                let p = pt!(col, row);
                if self.groups()[p].is_some() {
                    continue;
                }

                let Some(_) = self[p].and_then(|t| t.connections()) else {
                    continue;
                };

                let group = self.next_group;
                self.next_group += 1;
                self.flood_group(group, p);
            }
        }
    }

    fn step_grouped_traces(&mut self) -> bool {
        let mut any = false;

        for row in 0..self.rows {
            for col in 0..self.cols {
                let p = pt!(col, row);
                if self[p].is_some() {
                    continue;
                }

                macro_rules! assign {
                    ($t:expr) => {
                        let group = self.next_group;
                        self.next_group += 1;
                        assign!($t, group);
                    };
                    ($t:expr, $group:expr) => {
                        self[p] = Some($t);
                        self.flood_group($group, p);
                        any = true;
                    };
                }

                let constrained_false = self.forced_disconnected(p);
                if constrained_false.len() == 2 {
                    let mask = Dir::vec_to_mask(&constrained_false) ^ 0b1111;
                    let t = Trace::from_mask(mask).unwrap();
                    assign!(t);
                    continue;
                }

                let constrained_true = self.forced_connected(p);
                if constrained_true.len() == 2 {
                    let group = self.groups()[constrained_true[0].shift(p)].unwrap();
                    let mask = Dir::vec_to_mask(&constrained_true);
                    let t = Trace::from_mask(mask).unwrap();
                    assign!(t, group);
                    continue;
                }

                if constrained_true.len() == 1 {
                    let group = self.groups()[constrained_true[0].shift(p)].unwrap();

                    let true_mask = Dir::vec_to_mask(&constrained_true);
                    let false_mask = Dir::vec_to_mask(&constrained_false);
                    let mut possibilities = 0b1111 & !true_mask & !false_mask;

                    for dir in Dir::mask_to_vec(possibilities) {
                        let candidate = dir.shift(p);

                        // we can mark the candidate invalid if:
                        // 1. it already has >=2 constrained_true (so we would force a T)
                        // 2. it already has =1 constrained_true in our group (causes loop)

                        let candi_constr_true = self.forced_connected(candidate);
                        match candi_constr_true.len() {
                            2.. => possibilities &= !dir.value(),
                            1 => {
                                let adj = candi_constr_true[0].shift(candidate);
                                let adj_group = self.groups()[adj];
                                if adj_group == Some(group) {
                                    possibilities &= !dir.value();
                                }
                            }
                            _ => {}
                        }
                    }

                    if possibilities.count_ones() == 1 {
                        let mask = true_mask | possibilities;
                        let t = Trace::from_mask(mask).unwrap();
                        assign!(t, group);
                        continue;
                    }
                }
            }
        }

        any
    }

    #[allow(dead_code)]
    fn fill_grouped_traces(&mut self) {
        while self.step_grouped_traces() {}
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

impl<'a> Index<Point<usize>> for GroupRef<'a> {
    type Output = Option<usize>;

    fn index(&self, index: Point<usize>) -> &Self::Output {
        assert!(index.x < self.cols);
        assert!(index.y < self.rows);
        &self.groups[index.y * self.cols + index.x]
    }
}

impl<'a> Index<Point<usize>> for GroupRefMut<'a> {
    type Output = Option<usize>;

    fn index(&self, index: Point<usize>) -> &Self::Output {
        assert!(index.x < self.cols);
        assert!(index.y < self.rows);
        &self.groups[index.y * self.cols + index.x]
    }
}

impl<'a> IndexMut<Point<usize>> for GroupRefMut<'a> {
    fn index_mut(&mut self, index: Point<usize>) -> &mut Self::Output {
        assert!(index.x < self.cols);
        assert!(index.y < self.rows);
        &mut self.groups[index.y * self.cols + index.x]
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
                if !f.alternate()
                    && let Some(group) = self.groups()[pt!(col, row)]
                {
                    let c = Color::random_from_seed(group);
                    f.write_str(&fg_string(c))?;
                }

                match self[pt!(col, row)] {
                    Some(t) if f.alternate() => write!(f, "{:#}", t),
                    Some(t) => write!(f, "{}", t),
                    None if f.alternate() => f.write_char('.'),
                    None => f.write_char('·'),
                }?;

                if !f.alternate() {
                    f.write_str(RESET)?;
                }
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
    let mut board = Board::parse(data);
    board.fill_traces();
    board.assign_groups();

    /*[bench exclude]*/
    {
        println!("{}", board);
    }

    while board.step_grouped_traces() {
        /*[bench exclude]*/
        {
            println!("{}", board);
        }
    }

    board.print_time()
}

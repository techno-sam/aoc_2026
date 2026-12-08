use std::{
    collections::{HashMap, VecDeque},
    fs,
};
//use std::{fs::OpenOptions, io::Write};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};
use utils::{Point, matrix::Matrix, parse_complete};

type Pt = Point<isize>;

macro_rules! pt {
    ($x:expr, $y:expr) => {
        Pt { x: $x, y: $y }
    };
}

#[allow(dead_code)]
fn example() -> String {
    "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
    .trim_matches('\n')
    .to_owned()
}

#[allow(dead_code)]
fn example2() -> String {
    "
A is at 0,0
D is at 2,0
A is between B and C
D is between B and E
C is between D and E
X is +0,-0 from B
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = true;

fn main() {
    println!("AOC 2026 Day 07");

    let contents = fs::read_to_string("src/bin/day07/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example()), pt!(10185, 13797));
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example2()), pt!(-6, 0));
    }
}

type Tag = String;

#[derive(Debug, Clone)]
enum InstructionType {
    IsAt { x: usize, y: usize },
    Offset { x: isize, y: isize, from: Tag },
    Between { a: Tag, b: Tag },
}

impl InstructionType {
    /// get the tags that must be known first
    fn prereqs(&self) -> Vec<Tag> {
        match self {
            InstructionType::IsAt { .. } => vec![],
            InstructionType::Offset { from, .. } => vec![from.clone()],
            InstructionType::Between { a, b } => vec![a.clone(), b.clone()],
        }
    }
}

#[derive(Debug, Clone)]
struct Instruction {
    location: Tag,
    at: InstructionType,
}

impl Instruction {
    fn parse(input: &str) -> IResult<&str, Self> {
        let at = alt((
            preceded(
                tag("at "),
                separated_pair(complete::usize, complete::char(','), complete::usize),
            )
            .map(|(x, y)| InstructionType::IsAt { x, y }),
            preceded(
                tag("between "),
                separated_pair(complete::alpha1::<&str, _>, tag(" and "), complete::alpha1),
            )
            .map(|(a, b)| InstructionType::Between {
                a: a.to_string(),
                b: b.to_string(),
            }),
            separated_pair(
                separated_pair(complete::isize, complete::char(','), complete::isize),
                tag(" from "),
                complete::alpha1::<&str, _>,
            )
            .map(|((x, y), from)| InstructionType::Offset {
                x,
                y,
                from: from.to_string(),
            }),
        ));
        separated_pair(complete::alpha1, tag(" is "), at)
            .map(|(location, at)| Instruction {
                location: location.to_string(),
                at,
            })
            .parse(input)
    }

    fn apply(&self, locations: &mut HashMap<Tag, Pt>) -> Option<()> {
        match &self.at {
            InstructionType::IsAt { x, y } => {
                locations.insert(self.location.clone(), pt!(*x as isize, *y as isize));
            }
            InstructionType::Offset { x, y, from } => {
                let &Pt { x: x0, y: y0 } = locations.get(from)?;
                let p = pt!(x0 + *x, y0 + *y);
                locations.insert(self.location.clone(), p);
            }
            InstructionType::Between { a, b } => {
                let a = *locations.get(a)?;
                let b = *locations.get(b)?;
                locations.insert(self.location.clone(), (a + b) / 2);
            }
        }
        Some(())
    }
}

#[derive(Debug, Clone, Default)]
struct IndexMemo {
    idx: HashMap<Tag, usize>,
    rev: HashMap<usize, Tag>,
}

impl IndexMemo {
    fn idx_mut(&mut self, t: Tag) -> usize {
        let len = self.idx.len();
        let idx = *self.idx.entry(t.clone()).or_insert(len);
        self.rev.entry(idx).or_insert(t);
        idx
    }

    fn idx(&self, t: &str) -> usize {
        *self.idx.get(t).unwrap()
    }
}

fn part1(data: &str) -> Pt {
    let instrs = parse_complete(
        &mut separated_list1(complete::line_ending, Instruction::parse),
        data,
    );

    let mut instr_for = HashMap::new();
    for instr in instrs {
        instr_for
            .entry(instr.location.clone())
            .or_insert_with(Vec::new)
            .push(instr);
    }

    let mut frontier = VecDeque::new();
    let mut needed = Vec::new();
    frontier.push_back("SHOVEL".to_string());

    while let Some(instrs) = frontier.pop_front().and_then(|loc| instr_for.get(&loc)) {
        for instr in instrs {
            frontier.extend(instr.at.prereqs());
            needed.push(instr);
        }
    }

    let mut locations = HashMap::new();

    while let Some(needed) = needed.pop() {
        needed.apply(&mut locations);
    }

    *locations.get("SHOVEL").unwrap()
}

fn part2(data: &str) -> Pt {
    let instrs = parse_complete(
        &mut separated_list1(complete::line_ending, Instruction::parse),
        data,
    );

    let (indices, n_tags) = {
        let mut indices = IndexMemo::default();
        for instr in &instrs {
            indices.idx_mut(instr.location.clone());
            for pr in instr.at.prereqs() {
                indices.idx_mut(pr);
            }
        }
        let n_tags = indices.idx.len();
        (indices, n_tags)
    };

    // initialize matrices to be solved
    let mut mat_x = Matrix::<i128>::zero(instrs.len(), n_tags + 1);
    let mut mat_y = Matrix::<i128>::zero(instrs.len(), n_tags + 1);

    {
        let indices = indices.clone();
        mat_x.set_column_label(Box::new(move |col| {
            if col == n_tags {
                "".to_owned()
            } else {
                indices.rev.get(&col).unwrap().to_string()
            }
        }));
    }
    {
        let indices = indices.clone();
        mat_y.set_column_label(Box::new(move |col| {
            if col == n_tags {
                "".to_owned()
            } else {
                indices.rev.get(&col).unwrap().to_string()
            }
        }));
    }

    for (i, instr) in instrs.iter().enumerate() {
        let row_x = mat_x.row_mut(i);
        let row_y = mat_y.row_mut(i);

        match &instr.at {
            &InstructionType::IsAt { x, y } => {
                // (loc_i_x)*1 = x
                row_x[indices.idx(&instr.location)] = 1;
                row_x[n_tags] = x as i128;

                row_y[indices.idx(&instr.location)] = 1;
                row_y[n_tags] = y as i128;
            }
            &InstructionType::Offset { x, y, ref from } => {
                // (loc_i_x) = x + (from_i_x)
                // (loc_i_x)*1 + (from_i_x)*-1 = x
                row_x[indices.idx(&instr.location)] = 1;
                row_x[indices.idx(from)] = -1;
                row_x[n_tags] = x as i128;

                row_y[indices.idx(&instr.location)] = 1;
                row_y[indices.idx(from)] = -1;
                row_y[n_tags] = y as i128;
            }
            InstructionType::Between { a, b } => {
                // (a + b)/2 = loc
                // a + b = loc * 2
                // (a_i_x)*1 + (b_i_x)*1 + (loc_i_x)*-2 = 0
                row_x[indices.idx(a)] = 1;
                row_x[indices.idx(b)] = 1;
                row_x[indices.idx(&instr.location)] = -2;
                // implicit: row_x[n_tags] = 0;

                row_y[indices.idx(a)] = 1;
                row_y[indices.idx(b)] = 1;
                row_y[indices.idx(&instr.location)] = -2;
                // implicit: row_y[n_tags] = 0;
            }
        }
    }

    if cfg!(test) {
        println!("\n{mat_x}\n");
    }

    if cfg!(test) {
        println!("Forward Elim x");
    }
    let pivots_x = mat_x.forward_elim(cfg!(test));
    if cfg!(test) {
        println!("Backward Elim x");
    }
    mat_x.backward_elim(cfg!(test));

    if cfg!(test) {
        println!("Forward Elim y");
    }
    let pivots_y = mat_y.forward_elim(cfg!(test));
    if cfg!(test) {
        println!("Backward Elim y");
    }
    mat_y.backward_elim(cfg!(test));

    let goal_idx = indices.idx("X");
    let x_row = pivots_x
        .iter()
        .enumerate()
        .find(|(_, pivot)| **pivot == goal_idx)
        .map(|(r, _)| r)
        .unwrap();
    let y_row = pivots_y
        .iter()
        .enumerate()
        .find(|(_, pivot)| **pivot == goal_idx)
        .map(|(r, _)| r)
        .unwrap();

    let x = mat_x[(x_row, n_tags)];
    let y = mat_y[(y_row, n_tags)];

    /*if !cfg!(test) {
        /*[bench exclude]*/
        {
            let mut f = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open("mat_x.txt")
                .unwrap();
            write!(f, "{:#}", mat_x).unwrap();
        }
    }*/

    pt!(x as isize, y as isize)
}

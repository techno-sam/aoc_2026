use std::{
    collections::{HashMap, VecDeque},
    fs,
};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};
use utils::{Point, highlight, parse_complete};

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
".trim_matches('\n').to_owned()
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
    Beyond { base: Tag, halfway: Tag },
}

impl InstructionType {
    /// get the tags that must be known first
    fn prereqs(&self) -> Vec<Tag> {
        match self {
            InstructionType::IsAt { .. } => vec![],
            InstructionType::Offset { from, .. } => vec![from.clone()],
            InstructionType::Between { a, b } => vec![a.clone(), b.clone()],
            InstructionType::Beyond { base, halfway } => vec![base.clone(), halfway.clone()],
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
            InstructionType::Beyond { base, halfway } => {
                let base = *locations.get(base)?;
                let halfway = *locations.get(halfway)?;
                locations.insert(self.location.clone(), (halfway * 2) - base);
            }
        }
        Some(())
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
    let mut instrs = parse_complete(
        &mut separated_list1(complete::line_ending, Instruction::parse),
        data,
    );
    let mut beyonds = Vec::new();
    for instr in &instrs {
        match &instr.at {
            InstructionType::Between { a, b } => {
                beyonds.push(Instruction {
                    location: b.to_string(),
                    at: InstructionType::Beyond {
                        base: a.to_string(),
                        halfway: instr.location.to_string(),
                    },
                });
                beyonds.push(Instruction {
                    location: a.to_string(),
                    at: InstructionType::Beyond {
                        base: b.to_string(),
                        halfway: instr.location.to_string(),
                    },
                });
            }
            InstructionType::Offset { x, y, from } => beyonds.push(Instruction {
                location: from.to_string(),
                at: InstructionType::Offset {
                    x: -x,
                    y: -y,
                    from: instr.location.to_string(),
                },
            }),
            _ => (),
        }
    }
    instrs.extend(beyonds);

    let mut instr_for = HashMap::new();
    for instr in instrs {
        instr_for
            .entry(instr.location.clone())
            .or_insert_with(Vec::new)
            .push(instr);
    }

    let mut frontier = VecDeque::new();
    let mut is_ats = Vec::new();
    let mut needed = Vec::new();
    frontier.push_back("X".to_string());

    //while let Some(instrs) = frontier.pop_front().and_then(|loc| instr_for.remove(&loc)) {
    while let Some(loc) = frontier.pop_front() {
        let Some(instrs) = instr_for.remove(&loc) else {
            //println!("no instrs for {loc}");
            continue;
        };
        for instr in instrs {
            frontier.extend(instr.at.prereqs());
            if matches!(instr.at, InstructionType::IsAt { .. }) {
                is_ats.push(instr);
            } else {
                needed.push(instr);
            }
        }
    }

    needed.extend(is_ats);
    needed.extend(instr_for.into_values().flatten());

    let mut locations = HashMap::new();

    let needed = needed;
    let mut i = 1_usize;
    loop {
        let mut needed = needed.clone();
        let mut any = false;

        let n = needed.len();
        let mut j = 0_usize;

        while let Some(needed) = needed.pop() {
            j += 1;
            if locations.contains_key(&needed.location) {
                continue;
            }

            let applied = needed.apply(&mut locations).is_some();

            println!("[{j}/{n}] {needed:?} applied: {applied}");
            let reqs = needed.at.prereqs();
            if !reqs.is_empty() {
                print!("  ");
                for req in reqs {
                    let (r, g, b) = if locations.contains_key(&req) {
                        (0, 125, 0)
                    } else {
                        (125, 0, 0)
                    };
                    print!(" {}", highlight(&req, true, r, g, b));
                }
                println!();
            }
            any |= applied;
        }

        if !any {
            break;
        }

        i += 1;
        println!("\n\n\n\n\n\n\n\n\n\n");
        println!("=============================================================================");
        println!("Try {i}");
        println!("=============================================================================");
        println!("\n\n\n\n\n\n\n\n\n\n");
    }

    *locations.get("X").unwrap()
}

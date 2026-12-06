use std::{
    collections::{HashMap, HashSet},
    fs,
};

use nom::{IResult, Parser, character::complete, multi::separated_list1, sequence::separated_pair};
use utils::parse_complete;

#[allow(dead_code)]
fn example() -> String {
    "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"
    .trim_matches('\n')
    .to_owned()
}

const PART2: bool = false;

fn main() {
    println!("AOC 2026 Day 06");

    let contents = fs::read_to_string("src/bin/day06/input.txt").expect("Failed to read input");
    let contents = contents.trim_matches('\n');

    println!("Part 1: {}", part1(contents));

    if PART2 {
        println!("Part 2: {}", part2(contents));
    }
}

#[test]
fn test_p1() {
    assert_eq!(part1(&example()), 6);
}

#[test]
fn test_p2() {
    if PART2 {
        assert_eq!(part2(&example()), 42);
    }
}

struct Connection {
    from: usize,
    to: Vec<usize>,
}

impl Connection {
    fn parse(input: &str) -> IResult<&str, Self> {
        separated_pair(
            complete::usize,
            complete::char('-'),
            separated_list1(complete::char(','), complete::usize),
        )
        .map(|(from, to)| Self { from, to })
        .parse(input)
    }
}

#[derive(Clone, Default)]
struct Node {
    neighbours: HashSet<usize>,
}

#[derive(Clone, Default)]
struct Graph {
    nodes: HashMap<usize, Node>,
}

impl Graph {
    fn add(&mut self, conn: &Connection) {
        self.get_or_create_mut(conn.from)
            .neighbours
            .extend(conn.to.iter());

        for &to in &conn.to {
            self.get_or_create_mut(to).neighbours.insert(conn.from);
        }
    }

    fn get_or_create_mut(&mut self, id: usize) -> &mut Node {
        self.nodes.entry(id).or_default()
    }

    fn remove(&mut self, id: usize) {
        if let Some(node) = self.nodes.remove(&id) {
            for neighbour in node.neighbours {
                if let Some(neighbour) = self.nodes.get_mut(&neighbour) {
                    neighbour.neighbours.remove(&id);
                }
            }
        }
    }

    /// remove all edge nodes then return the last remaining
    fn prune_edges(&mut self) -> Option<usize> {
        let mut edges = HashSet::new();
        while self.nodes.len() > 1 {
            for (&id, node) in &self.nodes {
                if node.neighbours.len() < 4 {
                    edges.insert(id);
                }
            }

            for edge_node in edges.drain() {
                self.remove(edge_node);
            }
        }

        self.nodes.iter().next().map(|(id, _)| *id)
    }
}

fn part1(data: &str) -> usize {
    let connections = parse_complete(
        &mut separated_list1(complete::line_ending, Connection::parse),
        data,
    );

    let mut graph = Graph::default();
    for c in &connections {
        graph.add(c);
    }

    // the graph is a grid, we can just ablate the edges ring-by-ring
    graph.prune_edges().expect("single center")

    // graphviz ftw (neato is the most useful here)
    /*println!("digraph G {{");
    for Connection { from, to } in connections {
        print!("    {from} -> {{");
        for to in to {
            print!("{to} ");
        }
        println!("}};")
    }
    println!("}}");*/
}

fn part2(data: &str) -> usize {
    todo!();
}

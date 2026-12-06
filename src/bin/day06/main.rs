use std::{
    collections::{HashMap, HashSet},
    fs,
};

use nom::{IResult, Parser, character::complete, multi::separated_list1, sequence::separated_pair};
use utils::{Point, parse_complete};

type Pt = Point<isize>;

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

const PART2: bool = true;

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
        assert_eq!(part2(&example()), (12, 22).into());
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
    coord: Option<Pt>,
}

impl Node {
    fn rank(&self) -> usize {
        self.neighbours.len()
    }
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

    fn neighbours(&self, id: usize) -> impl Iterator<Item = (usize, &Node)> {
        self.nodes
            .get(&id)
            .into_iter()
            .flat_map(|n| n.neighbours.clone())
            .map(|i| (i, self.nodes.get(&i).unwrap()))
    }

    /// assigns coordinates by starting at a corner and spreading out
    /// Return: dimensions
    fn assign_coords_arbitrary(&mut self) -> Pt {
        macro_rules! pt {
            ($x:expr, $y:expr) => {
                Pt { x: $x, y: $y }
            };
        }

        let mut top_row = Vec::new();
        let mut left_col = Vec::new();
        let mut visited = HashSet::new();
        //let mut frontier = VecDeque::new();

        let (&cid, corner) = self.nodes.iter_mut().find(|(_, n)| n.rank() == 2).unwrap();
        corner.coord = Some(pt!(0, 0));
        visited.insert(cid);
        top_row.push(cid);
        left_col.push(cid);

        // arbitrarily pick one edge for the top and one for the left
        let (eid_x, eid_y) = {
            let mut ns = corner.neighbours.iter();
            let eid = *ns.next().unwrap();
            let next_eid = *ns.next().unwrap();
            (eid, next_eid)
        };

        // fill the top row
        let mut x = 1;
        let mut eid = eid_x;
        loop {
            let edge = self.get_or_create_mut(eid);
            edge.coord = Some(pt!(x, 0));
            visited.insert(eid);
            top_row.push(eid);
            x += 1;

            if edge.rank() == 2 {
                // end of the top row
                break;
            }

            eid = self
                .neighbours(eid)
                .find(|(id, n)| n.rank() <= 3 && !visited.contains(id))
                .unwrap()
                .0;
        }
        let cols = x;

        // fill the left column
        let mut y = 1;
        let mut eid = eid_y;
        loop {
            let edge = self.get_or_create_mut(eid);
            edge.coord = Some(pt!(0, y));
            visited.insert(eid);
            left_col.push(eid);
            y += 1;

            if edge.rank() == 2 {
                // end of the left column
                break;
            }

            eid = self
                .neighbours(eid)
                .find(|(id, n)| n.rank() <= 3 && !visited.contains(id))
                .unwrap()
                .0;
        }
        let rows = y;

        // flood fill rows from the top, replacing values of top_row as we go
        for y in 1..rows {
            // y is of the row being filled, we skip the leftmost column
            for (x, id) in top_row.iter_mut().enumerate().skip(1) {
                // id is a node that has one unvisited neighbor
                let unvisited = self
                    .neighbours(*id)
                    .map(|(i, _)| i)
                    .find(|i| !visited.contains(i))
                    .unwrap();
                self.get_or_create_mut(unvisited).coord = Some(pt!(x as isize, y));
                visited.insert(unvisited);
                *id = unvisited;
            }
        }

        assert!(self.nodes.iter().all(|(_, n)| n.coord.is_some()));
        pt!(cols, rows)
    }

    fn coords_or_panic(&mut self, id: usize) -> &mut Pt {
        self.nodes
            .get_mut(&id)
            .map(|n| &mut n.coord)
            .unwrap()
            .as_mut()
            .unwrap()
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

fn part2(data: &str) -> Pt {
    let align: Vec<(usize, Pt)> = if cfg!(test) {
        vec![
            (1, (11, 20).into()),
            (2, (10, 22).into()),
            (3, (12, 20).into()),
        ]
    } else {
        vec![
            (1, (47, 30).into()),
            (2, (29, 59).into()),
            (3, (56, 35).into()),
        ]
    };

    let target = if cfg!(test) { 7 } else { 2026 };

    let connections = parse_complete(
        &mut separated_list1(complete::line_ending, Connection::parse),
        data,
    );

    let mut graph = Graph::default();
    for c in &connections {
        graph.add(c);
    }

    let Pt { x: cols, y: rows } = graph.assign_coords_arbitrary();

    let exp_1 = align[0].1;
    let exp_2 = align[1].1;
    let exp_delta = exp_2 - exp_1;

    let real_1 = *graph.coords_or_panic(1);
    let real_2 = *graph.coords_or_panic(2);
    let real_delta = real_2 - real_1;

    // we may need to transpose, and we may need to flip

    let (cols, rows) = if real_delta.x.abs() == exp_delta.y.abs() {
        // transpose
        for node in graph.nodes.values_mut() {
            node.coord = node.coord.map(|Pt { x, y }| Pt {
                x: rows - y - 1,
                y: cols - x - 1,
            });
        }
        (rows, cols)
    } else {
        (cols, rows)
    };

    let real_1 = *graph.coords_or_panic(1);
    let real_2 = *graph.coords_or_panic(2);
    let real_delta = real_2 - real_1;

    // flip as needed
    let x_flip = (exp_delta.x.signum() / real_delta.x.signum()) == -1;
    let y_flip = (exp_delta.y.signum() / real_delta.y.signum()) == -1;

    for node in graph.nodes.values_mut() {
        node.coord = node.coord.map(|Pt { x, y }| Pt {
            x: if x_flip { cols - x - 1 } else { x },
            y: if y_flip { rows - y - 1 } else { y },
        });
    }


    // offset
    let real_1 = *graph.coords_or_panic(1);
    let delta = exp_1 - real_1;
    for node in graph.nodes.values_mut() {
        node.coord = node.coord.map(|p| p + delta );
    }

    for &(i, exp) in &align {
        assert_eq!(exp, *graph.coords_or_panic(i));
    }

    *graph.coords_or_panic(target)
}

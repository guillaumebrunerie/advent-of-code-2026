use std::{
    collections::HashMap,
    ops::{Div, Mul, SubAssign},
};

use crate::runner::{Input, Solver};
use regex::regex;

#[derive(Debug)]
enum Position {
    At { x: i64, y: i64 },
    Offset { from: String, x: i64, y: i64 },
    Between { from: String, to: String },
}

#[derive(Debug)]
struct Instruction {
    location: String,
    position: Position,
}

fn parse2(str: &str) -> Vec<Instruction> {
    str.trim()
        .lines()
        .map(|s| {
            if let Some(a) = regex!(r"([A-Z]+) is at ([0-9]+),([0-9]+)").captures(s) {
                Instruction {
                    location: String::from(a.get(1).unwrap().as_str()),
                    position: Position::At {
                        x: a.get(2).unwrap().as_str().parse().unwrap(),
                        y: a.get(3).unwrap().as_str().parse().unwrap(),
                    },
                }
            } else if let Some(a) =
                regex!(r"([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)").captures(s)
            {
                Instruction {
                    location: String::from(a.get(1).unwrap().as_str()),
                    position: Position::Offset {
                        from: String::from(a.get(4).unwrap().as_str()),
                        x: a.get(2).unwrap().as_str().parse().unwrap(),
                        y: a.get(3).unwrap().as_str().parse().unwrap(),
                    },
                }
            } else if let Some(a) = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").captures(s)
            {
                Instruction {
                    location: String::from(a.get(1).unwrap().as_str()),
                    position: Position::Between {
                        from: String::from(a.get(2).unwrap().as_str()),
                        to: String::from(a.get(3).unwrap().as_str()),
                    },
                }
            } else {
                panic!("Invalid line: {s}");
            }
        })
        .collect()
}

fn parse(str: &str) -> HashMap<String, Position> {
    let mut result = HashMap::new();
    for Instruction { location, position } in parse2(str) {
        result.insert(location, position);
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct FPoint {
    x: f64,
    y: f64,
}

impl FPoint {
    const ZERO: Self = FPoint { x: 0.0, y: 0.0 };

    fn from(x: i64, y: i64) -> Self {
        Self {
            x: x as f64,
            y: y as f64,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
struct Equation {
    data: Vec<f64>,
    cst: FPoint,
}

impl SubAssign for Equation {
    fn sub_assign(&mut self, rhs: Self) {
        for (i, v) in rhs.data.iter().enumerate() {
            self.data[i] -= v;
        }
        self.cst.x -= rhs.cst.x;
        self.cst.y -= rhs.cst.y;
    }
}

impl Div<f64> for Equation {
    type Output = Equation;

    fn div(self, rhs: f64) -> Self::Output {
        Equation {
            data: self.data.iter().map(|v| v / rhs).collect(),
            cst: FPoint {
                x: self.cst.x / rhs,
                y: self.cst.y / rhs,
            },
        }
    }
}

impl Mul<f64> for Equation {
    type Output = Equation;

    fn mul(self, rhs: f64) -> Self::Output {
        Equation {
            data: self.data.iter().map(|v| v * rhs).collect(),
            cst: FPoint {
                x: self.cst.x * rhs,
                y: self.cst.y * rhs,
            },
        }
    }
}

#[derive(Debug)]
struct Parsed {
    nodes: Vec<String>,
    equations: Vec<Equation>,
}

fn parse3(str: &str) -> Parsed {
    let mut nodes = vec![];
    let mut equations = vec![];

    let mut add_node = |s: String| {
        if !nodes.contains(&s) {
            nodes.push(s);
        }
    };

    for Instruction { location, position } in parse2(str) {
        add_node(location);
        match position {
            Position::At { x: _, y: _ } => {}
            Position::Offset { from, x: _, y: _ } => add_node(from),
            Position::Between { from, to } => {
                add_node(from);
                add_node(to)
            }
        }
    }

    let mut add_equation = |vars: Vec<(String, f64)>, cst: FPoint| {
        let mut equation = vec![0.0; nodes.len()];
        for (var, value) in vars {
            let i = nodes.iter().position(|v| *v == var).unwrap();
            equation[i] = value;
        }
        equations.push(Equation {
            data: equation,
            cst,
        })
    };

    for Instruction { location, position } in parse2(str) {
        match position {
            Position::At { x, y } => add_equation(vec![(location, 1.0)], FPoint::from(x, y)),
            Position::Offset { from, x, y } => {
                add_equation(vec![(location, 1.0), (from, -1.0)], FPoint::from(x, y))
            }
            Position::Between { from, to } => add_equation(
                vec![(location, 1.0), (from, -0.5), (to, -0.5)],
                FPoint::ZERO,
            ),
        }
    }

    Parsed { nodes, equations }
}

pub fn solve(str: &str, xxx: String) -> (String, String) {
    let data = parse(str);

    // Part 1

    fn process(
        location: String,
        processed: &mut HashMap<String, (i64, i64)>,
        data: &HashMap<String, Position>,
    ) -> (i64, i64) {
        match processed.get(location.as_str()) {
            Some((x, y)) => (*x, *y),
            None => {
                let xy = match data.get(location.as_str()).unwrap() {
                    Position::At { x, y } => (*x, *y),
                    Position::Offset { from, x, y } => {
                        let (other_x, other_y) = process(from.clone(), processed, data);
                        (*x + other_x, y + other_y)
                    }
                    Position::Between { from, to } => {
                        let (x1, y1) = process(from.clone(), processed, data);
                        let (x2, y2) = process(to.clone(), processed, data);
                        ((x1 + x2) / 2, (y1 + y2) / 2)
                    }
                };
                processed.insert(location, xy);
                xy
            }
        }
    }
    let mut processed = HashMap::new();
    let (x, y) = process(String::from("SHOVEL"), &mut processed, &data);
    let part1 = format!("{x},{y}");

    // Part 2

    let Parsed {
        nodes,
        mut equations,
    } = parse3(str);
    for i in 0..nodes.len() {
        let Some((k_pivot, pivot)) = equations.iter().enumerate().find(|(_, equation)| {
            equation
                .data
                .iter()
                .enumerate()
                .all(|(j, &v)| j > i || (j == i && v != 0.0) || (j < i && v == 0.0))
        }) else {
            continue;
        };
        let pivot = pivot.clone() / pivot.data[i];

        for (k, equation) in &mut equations.iter_mut().enumerate() {
            if k == k_pivot {
                continue;
            }
            *equation -= pivot.clone() * equation.data[i];
        }
    }

    let x_i = nodes.iter().position(|node| *node == xxx).unwrap();
    let equation = equations
        .iter()
        .find(|&equation| {
            equation
                .data
                .iter()
                .enumerate()
                .all(|(j, &v)| j > x_i || (j == x_i && v != 0.0) || (j < x_i))
        })
        .unwrap();
    let equation = equation.clone() / equation.data[x_i];

    // for equation in &equations {
    //     let mut had_something = false;
    //     for (i, &v) in equation.data.iter().enumerate() {
    //         if v == 0.0 {
    //             continue;
    //         }
    //         if had_something {
    //             if v < 0.0 {
    //                 print!(" - ")
    //             } else {
    //                 print!(" + ")
    //             }
    //         }
    //         had_something = true;
    //         if v == 1.0 || v == -1.0 {
    //             print!("{}", nodes[i])
    //         } else {
    //             print!("{} × {}", if v > 0.0 { v } else { -v }, nodes[i])
    //         }
    //     }
    //     if had_something {
    //         println!(" = {}, {}", equation.cst.x, equation.cst.y)
    //     } else if equation.cst != FPoint::ZERO {
    //         println!("ERROR")
    //     }
    // }
    // println!("HERE: {equation:#?}");

    let part2 = format!("{},{}", equation.cst.x, equation.cst.y);
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = String;
    type T = String;
    fn test_input(&self) -> Vec<(Input, Self::T)> {
        vec![(
            Input::Str(
                "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
            ),
            String::from("C"),
        )]
    }

    fn real_input(&self) -> (Input, Self::T) {
        (Input::File("day7"), String::from("X"))
    }

    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>) {
        (
            Some(String::from("11830,11144")),
            Some(String::from("12567,15474")),
        )
    }

    fn solve(&self, str: &str, data: Self::T) -> (Self::O, Self::O) {
        solve(str, data)
    }
}

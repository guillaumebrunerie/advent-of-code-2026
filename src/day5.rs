use std::collections::HashSet;

use crate::runner::{Input, Solver};

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

fn limit(v: i64, original_v: i64) -> i64 {
    if v <= 9999 { v } else { original_v }
}

impl Instruction {
    fn parse(str: &str) -> Self {
        if str.chars().nth(0) != Some('[') || str.chars().last() != Some(']') {
            panic!("Invalid input")
        }
        let str = &str[1..str.len() - 1];
        if str == "oct" {
            Instruction::Octal
        } else if str == "bksp" {
            Instruction::Backspace
        } else if str.chars().nth(0) == Some('*') {
            Instruction::Multiply(str[1..str.len()].parse::<i64>().unwrap())
        } else if str.chars().nth(0) == Some('/') {
            Instruction::Divide(str[1..str.len()].parse::<i64>().unwrap())
        } else if str.contains("->") {
            let mut i = str.split("->");
            let [Some(a), Some(b)] = [i.next(), i.next()] else {
                panic!("Invalid instruction {str}");
            };
            Instruction::Replace(a.parse().unwrap(), b.parse().unwrap())
        } else {
            Instruction::Append(str.parse().unwrap())
        }
    }

    fn apply(self, v: i64) -> i64 {
        limit(
            match self {
                Instruction::Append(n) => v * 10 + n,
                Instruction::Multiply(n) => v * n,
                Instruction::Divide(n) => v / n,
                Instruction::Replace(a, b) => v
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap(),
                Instruction::Octal => format!("{:o}", v).parse().unwrap(),
                Instruction::Backspace => v / 10,
            },
            v,
        )
    }
}

fn accessible_from(
    instructions: &[Instruction],
    values: &[i64],
    already_reached: &mut HashSet<i64>,
) -> Vec<i64> {
    let mut result = vec![];
    for i in instructions {
        for v in values {
            let r = i.apply(*v);
            if !already_reached.contains(&r) {
                result.push(r);
                already_reached.insert(r);
            }
        }
    }
    result
}

fn accessible_in_n_steps(instructions: &[Instruction], n: i32) -> Vec<i64> {
    let mut already_reached = HashSet::new();
    already_reached.insert(0);
    let mut values = vec![0];
    for _ in 0..n {
        values = accessible_from(instructions, &values, &mut already_reached);
    }
    already_reached.iter().map(|v| *v).collect::<Vec<i64>>()
}

fn accessible(instructions: &[Instruction]) -> Vec<i64> {
    let mut already_reached = HashSet::new();
    already_reached.insert(0);
    let mut values = vec![0];
    while values.len() > 0 {
        values = accessible_from(instructions, &values, &mut already_reached);
    }
    already_reached.iter().map(|v| *v).collect::<Vec<i64>>()
}

fn parse(str: &str) -> Vec<Instruction> {
    str.trim()
        .split(" ")
        .map(|s| Instruction::parse(s))
        .collect()
}

pub fn solve(str: &str) -> (i64, i64) {
    let data = parse(str);
    let part1 = accessible_in_n_steps(&data, 3).iter().sum::<i64>();
    let part2 = accessible(&data).iter().sum::<i64>();
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, ())> {
        vec![(Input::Str("[9] [*9] [/2] [1->9] [oct] [bksp]"), ())]
    }

    fn real_input(&self) -> (Input, ()) {
        (Input::File("day5"), ())
    }

    fn expected_result(&self) -> (Option<i64>, Option<i64>) {
        (Some(22118), Some(43595896))
    }

    fn solve(&self, str: &str, _: ()) -> (i64, i64) {
        solve(str)
    }
}

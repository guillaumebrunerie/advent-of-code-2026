use std::collections::HashSet;

use regex::regex;

use crate::runner::{Input, Solver};

#[derive(Clone, Copy)]
enum Condition {
    None,
    LessThan(i64),
    GreaterThan(i64),
}

impl Condition {
    fn satisfies(self, acc: i64) -> bool {
        match self {
            Condition::None => true,
            Condition::LessThan(n) => acc < n,
            Condition::GreaterThan(n) => acc > n,
        }
    }
}

#[derive(Clone, Copy)]
enum Operation {
    Addition,
    Substraction,
}

#[derive(Clone, Copy)]
struct Interval {
    min: i64,
    max: i64,
}

impl Interval {
    fn from(min: i64, max: i64) -> Self {
        Self { min, max }
    }

    fn is_before(&self, interval: &Self) -> bool {
        interval.min > self.max + 1
    }

    fn is_after(&self, interval: &Self) -> bool {
        self.min > interval.max + 1
    }

    fn touches(&self, interval: &Self) -> bool {
        (self.min <= interval.max + 1) && (interval.min <= self.max + 1)
    }
}

struct Intervals {
    data: Vec<Interval>,
}

impl Intervals {
    fn new() -> Self {
        Self { data: vec![] }
    }

    fn from(v: i64) -> Self {
        Self {
            data: vec![Interval::from(v, v)],
        }
    }

    fn insert(&mut self, interval: Interval) {
        if interval.min > interval.max {
            return;
        }
        let intersecting: Vec<_> = self.data.iter().filter(|i| i.touches(&interval)).collect();
        let new_interval = Interval::from(
            intersecting
                .first()
                .map_or(interval.min, |i| interval.min.min(i.min)),
            intersecting
                .last()
                .map_or(interval.max, |i| interval.max.max(i.max)),
        );

        let start = self.data.partition_point(|i| i.is_before(&new_interval));
        let end = self.data.partition_point(|i| !i.is_after(&new_interval));

        self.data.splice(start..end, [new_interval]);
    }

    fn len(&self) -> i64 {
        self.data
            .iter()
            .map(|interval| interval.max - interval.min + 1)
            .sum()
    }
}

#[derive(Clone, Copy)]
struct Instruction {
    op: Operation,
    n: i64,
    condition: Condition,
}

impl Instruction {
    fn apply(self, acc: i64) -> i64 {
        if !self.condition.satisfies(acc) {
            return acc;
        }
        match self.op {
            Operation::Addition => acc + self.n,
            Operation::Substraction => self.n - acc,
        }
    }

    fn reverse_apply_interval(self, acc: Interval) -> Vec<Interval> {
        match (self.condition, self.op, self.n) {
            (Condition::None, Operation::Addition, n) => {
                // acc = acc + n
                vec![Interval::from(acc.min - n, acc.max - n)]
            }
            (Condition::None, Operation::Substraction, n) => {
                // acc = n - acc
                vec![Interval::from(n - acc.max, n - acc.min)]
            }
            (Condition::LessThan(k), Operation::Addition, n) => {
                // acc = acc + n if acc < k
                vec![
                    Interval::from(acc.min - n, (k - 1).min(acc.max - n)),
                    Interval::from(k.max(acc.min), acc.max),
                ]
            }
            (Condition::LessThan(k), Operation::Substraction, n) => {
                vec![
                    Interval::from(n - acc.max, (k - 1).min(n - acc.min)),
                    Interval::from(k.max(acc.min), acc.max),
                ]
            }
            (Condition::GreaterThan(k), Operation::Addition, n) => {
                vec![
                    Interval::from(acc.min, k.min(acc.max)),
                    Interval::from((k + 1).max(acc.min - n), acc.max - n),
                ]
            }
            (Condition::GreaterThan(k), Operation::Substraction, n) => {
                vec![
                    Interval::from(acc.min, k.min(acc.max)),
                    Interval::from((k + 1).max(n - acc.max), n - acc.min),
                ]
            }
        }
    }

    fn reverse_apply_multiple_intervals(self, accs: Intervals) -> Intervals {
        let mut result = Intervals::new();
        for acc in accs.data {
            for interval in self.reverse_apply_interval(acc) {
                result.insert(interval);
            }
        }
        result
    }
}

fn parse(str: &str) -> Vec<Instruction> {
    str.trim()
        .lines()
        .map(|s| {
            let condition = if let Some(a) = regex!(r"if acc < (-?[0-9]+)$").captures(s) {
                Condition::LessThan(a.get(1).unwrap().as_str().parse().unwrap())
            } else if let Some(a) = regex!(r"if acc > (-?[0-9]+)$").captures(s) {
                Condition::GreaterThan(a.get(1).unwrap().as_str().parse().unwrap())
            } else {
                Condition::None
            };
            if let Some(a) = regex!(r"^acc = acc \+ (-?[0-9]+)").captures(s) {
                Instruction {
                    op: Operation::Addition,
                    n: a.get(1).unwrap().as_str().parse().unwrap(),
                    condition,
                }
            } else if let Some(a) = regex!(r"^acc = (-?[0-9]+) - acc").captures(s) {
                Instruction {
                    op: Operation::Substraction,
                    n: a.get(1).unwrap().as_str().parse().unwrap(),
                    condition,
                }
            } else {
                panic!("Invalid instruction {s}")
            }
        })
        .collect()
}

pub fn solve(str: &str) -> (i64, i64) {
    let mut data = parse(str);

    let mut acc = 2026;
    for instruction in &data {
        acc = instruction.apply(acc);
    }
    let part1 = acc;

    let mut accs = Intervals::from(2026);
    data.reverse();
    for (i, instruction) in data.iter().enumerate() {
        accs = instruction.reverse_apply_multiple_intervals(accs);
        // println!(
        //     "{:?} ({} intervals, {}/{})",
        //     accs.len(),
        //     accs.data.len(),
        //     i + 1,
        //     data.len()
        // );
    }
    let part2 = accs.len() as i64;

    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, Self::T)> {
        vec![(Input::File("day11_example"), ())]
    }

    fn real_input(&self) -> (Input, Self::T) {
        (Input::File("day11"), ())
    }

    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>) {
        (Some(15492093), Some(199818374450364))
    }

    fn solve(&self, str: &str, _: Self::T) -> (Self::O, Self::O) {
        solve(str)
    }
}

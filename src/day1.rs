use std::collections::HashMap;

use crate::runner::{Input, Solver};

fn parse(str: &str) -> Vec<i64> {
    str.trim()
        .split("\n")
        .map(|s| s.parse::<i64>().unwrap())
        .collect()
}

pub fn solve(str: &str) -> (i64, i64) {
    let data = parse(str);
    let mut map = HashMap::new();
    for i in data {
        let entry = map.entry(i).or_insert(0);
        *entry += 1;
    }
    let mut x: Vec<(&i64, &i64)> = map.iter().collect();
    x.sort_by_key(|(_, v)| -**v);
    let first_three: Vec<i64> = x.iter().take(3).map(|(k, _)| **k).collect();
    let [a, b, c] = first_three[..] else {
        panic!("Not enough data")
    };

    x.reverse();
    let last_three: Vec<i64> = x.iter().take(3).map(|(k, _)| **k).collect();
    let [d, e, f] = last_three[..] else {
        panic!("Not enough data")
    };

    (a * b * c, d * e * f)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, ())> {
        vec![(Input::File("day1_example"), ())]
    }

    fn real_input(&self) -> (Input, ()) {
        (Input::File("day1"), ())
    }

    fn expected_result(&self) -> (Option<i64>, Option<i64>) {
        (Some(57062816), Some(163021374))
    }

    fn solve(&self, str: &str, _: ()) -> (i64, i64) {
        solve(str)
    }
}

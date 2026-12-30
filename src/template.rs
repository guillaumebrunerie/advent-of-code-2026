use crate::runner::{Input, Solver};

fn parse(str: &str) -> Vec<i32> {
    str.trim()
        .lines()
        .map(|s| s.parse::<i32>().unwrap())
        .collect()
}

pub fn solve(str: &str) -> (i64, i64) {
    let data = parse(str);
    let part1 = 0;
    let part2 = 0;
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, Self::T)> {
        vec![(Input::Str("abc"), ()), (Input::File("dayX_example"), ())]
    }

    fn real_input(&self) -> (Input, Self::T) {
        (Input::File("dayX"), ())
    }

    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>) {
        (None, None)
    }

    fn solve(&self, str: &str, _: Self::T) -> (Self::O, Self::O) {
        solve(str)
    }
}

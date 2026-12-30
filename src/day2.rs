use crate::runner::{Input, Solver};

fn parse_char(char: char) -> i64 {
    match char {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character '{char}'"),
    }
}

fn parse(str: &str) -> Vec<i64> {
    str.trim().chars().map(|s| parse_char(s)).collect()
}

fn apply_moves(moves: &[i64]) -> i64 {
    let mut position = 0;
    for m in moves {
        position += (m - (position % 6) + 5) % 6 + 1;
    }
    position
}

pub fn solve(str: &str) -> (i64, i64) {
    let mut moves = parse(str);
    let part1 = apply_moves(&moves);

    moves.sort_by_key(|k| (6 - k) % 6);
    let part2 = apply_moves(&moves);
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, ())> {
        vec![
            (Input::Str("obbvb"), ()),
            (Input::Str("roygbv"), ()),
            (Input::Str("vbgyor"), ()),
            (Input::Str("vvvvvv"), ()),
            (Input::Str("rybryb"), ()),
            (Input::Str("vrvbvg"), ()),
            (Input::Str("groovyyoyo"), ()),
            (Input::Str("roygbvroygbvroygbv"), ()),
        ]
    }

    fn real_input(&self) -> (Input, ()) {
        (Input::File("day2"), ())
    }

    fn expected_result(&self) -> (Option<i64>, Option<i64>) {
        (Some(3544), Some(5683))
    }

    fn solve(&self, str: &str, _: ()) -> (i64, i64) {
        solve(str)
    }
}

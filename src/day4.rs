use crate::runner::{Input, Solver};

fn parse(str: &str) -> Vec<&str> {
    str.trim().split("\n").collect()
}

fn parse2(str: &str) -> String {
    str.trim().replace("\n", "")
}

fn can_be_done_in_n_instructions(str: &str, n: i64) -> bool {
    let mut pattern = vec!['?'; n as usize];
    for (i, c) in str.chars().enumerate() {
        let k = (i as i64) % n;
        let p = pattern[k as usize];
        if p != '?' && c != '?' && p != c {
            return false;
        }
        if p == '?' {
            pattern[k as usize] = c
        }
    }
    true
}

fn calculate_instructions_count(str: &str) -> i64 {
    for i in 1..=str.len() {
        if can_be_done_in_n_instructions(&str, i as i64) {
            return i as i64;
        }
    }
    panic!("Could not generate {str}")
}

pub fn solve(str: &str) -> (i64, i64) {
    let data = parse(str);
    let mut count1 = 0;
    for s in data {
        count1 += calculate_instructions_count(s)
    }

    let count2 = calculate_instructions_count(&parse2(str));
    (count1, count2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, ())> {
        vec![
            (
                Input::Str(
                    "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
                ),
                (),
            ),
            (
                Input::Str(
                    "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r",
                ),
                (),
            ),
        ]
    }

    fn real_input(&self) -> (Input, ()) {
        (Input::File("day4"), ())
    }

    fn expected_result(&self) -> (Option<i64>, Option<i64>) {
        (Some(8117), Some(1898))
    }

    fn solve(&self, str: &str, _: ()) -> (i64, i64) {
        solve(str)
    }
}

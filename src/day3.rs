use crate::runner::{Input, Solver};

fn parse(str: &str) -> Vec<Vec<bool>> {
    str.trim()
        .split("\n")
        .map(|s| s.trim().chars().map(|c| c == '#').collect())
        .collect()
}

pub fn solve(str: &str) -> (i64, i64) {
    let data = parse(str);
    let height = data.len();
    let width = data[0].len();

    let mut positions = vec![];
    for x in 0..width {
        for y in 0..height {
            if data[y][x] {
                positions.push((x as i32, y as i32));
            }
        }
    }

    let mut count1 = 0;
    let mut count2 = 0;
    for i in 0..positions.len() {
        for j in (i + 1)..positions.len() {
            let p = positions[i];
            let q = positions[j];
            let x2 = p.0 - (q.1 - p.1);
            let y2 = p.1 + (q.0 - p.0);
            if x2 < 0
                || x2 >= width as i32
                || y2 < 0
                || y2 >= height as i32
                || !data[y2 as usize][x2 as usize]
            {
                continue;
            }
            let x3 = q.0 - (q.1 - p.1);
            let y3 = q.1 + (q.0 - p.0);
            if x3 < 0
                || x3 >= width as i32
                || y3 < 0
                || y3 >= height as i32
                || !data[y3 as usize][x3 as usize]
            {
                continue;
            }
            if p.1 == q.1 {
                count1 += 1
            }
            count2 += 1
        }
    }
    count2 /= 2;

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
                    "#.###
.##.#
##.##
.#.#.
.##.#",
                ),
                (),
            ),
            (
                Input::Str(
                    "#######
#######
#######
#######
#######
#######
#######",
                ),
                (),
            ),
        ]
    }

    fn real_input(&self) -> (Input, ()) {
        (Input::File("day3"), ())
    }

    fn expected_result(&self) -> (Option<i64>, Option<i64>) {
        (Some(294), Some(1317))
    }

    fn solve(&self, str: &str, _: ()) -> (i64, i64) {
        solve(str)
    }
}

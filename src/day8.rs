use crate::runner::{Input, Solver};

#[derive(Debug)]
struct Data {
    seed: String,
    start: i64,
    length: i64,
}

fn parse(str: &str) -> Data {
    let mut lines = str.trim().lines();
    let seed = lines.next().unwrap().split(" ").last().unwrap().to_string();
    let start = lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string()
        .parse()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string()
        .parse()
        .unwrap();
    Data {
        seed,
        start,
        length,
    }
}

fn length_after_step(initial_length: i64, steps: i64) -> i64 {
    if steps < 0 {
        return 0;
    }
    initial_length + steps * (steps + 1) / 2
}

fn get_character(seed: &str, pos: i64) -> char {
    if pos <= seed.len() as i64 {
        return seed.chars().nth((pos - 1) as usize).unwrap();
    }
    let mut guessed_step = f32::sqrt(((pos - seed.len() as i64) * 2) as f32).round() as i64 - 2;
    if length_after_step(seed.len() as i64, guessed_step) >= pos {
        panic!("Invalid guessed_step {guessed_step} for pos {pos}");
    }
    while length_after_step(seed.len() as i64, guessed_step) < pos {
        guessed_step += 1
    }
    let offset = pos - length_after_step(seed.len() as i64, guessed_step - 1);
    let new_pos = 2 * guessed_step - offset;
    get_character(seed, new_pos)
}

fn get_password(data: &Data) -> String {
    let mut result = String::new();
    for i in 0..data.length {
        result += format!("{}", get_character(&data.seed, data.start + i)).as_str();
    }
    result
}

pub fn solve(str: &str) -> (String, String) {
    let data = parse(str);
    let part1 = get_password(&data);
    let part2 = get_password(&Data {
        start: data.start + 100000000000000,
        ..data
    });
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = String;
    type T = ();
    fn test_input(&self) -> Vec<(Input, ())> {
        vec![(Input::File("day8_example"), ())]
    }

    fn real_input(&self) -> (Input, ()) {
        (Input::File("day8"), ())
    }

    fn expected_result(&self) -> (Option<String>, Option<String>) {
        (
            Some(String::from("ngtrwmtgjwmkktrw")),
            Some(String::from("ggmkngjwrtkngjmw")),
        )
    }

    fn solve(&self, str: &str, _: ()) -> (String, String) {
        solve(str)
    }
}

use std::{fmt::Display, fs, time};

#[derive(Copy, Clone)]
pub enum Input {
    File(&'static str),
    Str(&'static str),
}

impl Input {
    fn load(self) -> String {
        match self {
            Input::File(file) => fs::read_to_string(format!("src/{file}.txt"))
                .unwrap_or_else(|_| panic!("Could not find file {file}")),
            Input::Str(str) => String::from(str),
        }
    }

    fn label(self) -> String {
        match self {
            Input::File(file) => format!("file 'src/{file}.txt'"),
            Input::Str(str) => format!("\n  {}", str.replace("\n", "\n  ")),
        }
    }
}

pub trait Solver {
    type O: PartialEq + Display;
    type T;
    fn real_input(&self) -> (Input, Self::T);
    fn solve(&self, input: &str, additional_data: Self::T) -> (Self::O, Self::O);
    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>);
    fn test_input(&self) -> Vec<(Input, Self::T)>;

    fn test_solve(&self, i: (Input, Self::T)) {
        let mut total_duration = time::Duration::ZERO;
        self.solve_with(i, false, &mut total_duration);
    }

    fn solve_with(
        &self,
        (input, additional_data): (Input, Self::T),
        is_real_input: bool,
        total_duration: &mut time::Duration,
    ) {
        println!("\n\x1b[1;34mSolving {}\x1b[0m", input.label());
        let input = input.load();

        // Run the solver and time it
        let start = time::Instant::now();
        let (part1, part2) = self.solve(&input, additional_data);
        let end = time::Instant::now();
        let duration = end.duration_since(start);
        *total_duration += duration;
        println!("\x1b[1;32mPart 1:\x1b[0m {part1}");
        println!("\x1b[1;32mPart 2:\x1b[0m {part2}");

        // Compare to the expected results
        if is_real_input {
            let (expected_part1, expected_part2) = self.expected_result();
            match expected_part1 {
                Some(e1) => {
                    if e1 != part1 {
                        println!(
                            "\x1b[1;31mUnexpected result for part 1: want {e1}, got {part1}.\x1b[0m"
                        );
                    }
                }
                None => println!("\x1b[1;31mMissing expected result for part 1.\x1b[0m"),
            }
            match expected_part2 {
                Some(e2) => {
                    if e2 != part2 {
                        println!(
                            "\x1b[1;31mUnexpected result for part 2: want {e2}, got {part2}.\x1b[0m"
                        );
                    }
                }
                None => println!("\x1b[1;31mMissing expected result for part 2.\x1b[0m"),
            }
        }

        // Statistics
        if is_real_input {
            println!(
                "({}ms, total: {}ms)",
                duration.as_secs_f32() * 1000.0,
                total_duration.as_secs_f32() * 1000.0
            )
        }
    }
}

pub trait DynSolver {
    fn run_with_real_input(&self, total_duration: &mut time::Duration);
    fn run_with_test_input(&self);
}

impl<S: Solver> DynSolver for S {
    fn run_with_real_input(&self, total_duration: &mut time::Duration) {
        self.solve_with(self.real_input(), true, total_duration);
    }

    fn run_with_test_input(&self) {
        for test_input in self.test_input() {
            self.test_solve(test_input);
        }
        let mut total_duration = time::Duration::ZERO;
        self.solve_with(self.real_input(), true, &mut total_duration);
    }
}

pub struct Runner2 {
    total_duration: time::Duration,
    solvers: Vec<&'static dyn DynSolver>,
}

impl Runner2 {
    pub fn new(solvers: Vec<&'static dyn DynSolver>) -> Self {
        return Self {
            total_duration: time::Duration::ZERO,
            solvers,
        };
    }

    pub fn run(&self) {
        let mut total_duration = time::Duration::ZERO;
        for s in &self.solvers {
            s.run_with_real_input(&mut total_duration);
        }
    }

    pub fn run_last(&self) {
        let Some(s) = self.solvers.last() else { return };
        s.run_with_test_input();
    }
}

// pub struct Runner {
//     total_duration: time::Duration,
// }

// impl Runner {
//     pub fn new() -> Self {
//         return Self {
//             total_duration: time::Duration::ZERO,
//         };
//     }

//     pub fn solve<T: Fn(&str)>(&mut self, solve_fn: T, file: &str) {
//         println!("");
//         println!("Solving {file}...");
//         let Ok(data) = fs::read_to_string(format!("src/{file}.txt")) else {
//             panic!("Could not find file {file}")
//         };
//         self.solve_with(solve_fn, &data);
//     }

//     pub fn solve_from_data<T: Fn(&str)>(&mut self, solve_fn: T, data: &str) {
//         println!("");
//         println!("Solving for '{data}'...");
//         self.solve_with(solve_fn, &data);
//     }

//     fn solve_with<T: Fn(&str)>(&mut self, solve_fn: T, data: &str) {
//         let start = time::Instant::now();
//         solve_fn(data);
//         let end = time::Instant::now();
//         let duration = end.duration_since(start);
//         self.total_duration += duration;
//         println!(
//             "({}ms, total: {}ms)",
//             duration.as_secs_f32() * 1000.0,
//             self.total_duration.as_secs_f32() * 1000.0
//         )
//     }
// }

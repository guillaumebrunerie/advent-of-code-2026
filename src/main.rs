#![allow(dead_code)]

mod runner;

mod astar;

mod day1;
mod day10;
mod day11;
mod day12;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;

fn main() {
    runner::Runner2::new(vec![
        &day1::S {},
        &day2::S {},
        &day3::S {},
        &day4::S {},
        &day5::S {},
        &day6::S {},
        &day7::S {},
        &day8::S {},
        &day9::S {},
        &day10::S {},
        // &day11::S {},
        // &day12::S {},
    ])
    .run_last()
}

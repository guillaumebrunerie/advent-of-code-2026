use std::{
    collections::HashMap,
    fmt::{Debug, Display},
    hash::Hash,
};

use crate::{
    astar::{Graph, a_star},
    runner::{Input, Solver},
};

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct VecPoint {
    points: Vec<Point>,
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Display for VecPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for p in &self.points {
            write!(f, "{},{} ", p.x, p.y)?
        }
        Ok(())
    }
}

impl Point {
    fn apply(self, direction: Direction) -> Self {
        let Point { x, y } = self;
        match direction {
            Direction::Left => Point { x: x - 1, y },
            Direction::Right => Point { x: x + 1, y },
            Direction::Up => Point { x, y: y - 1 },
            Direction::Down => Point { x, y: y + 1 },
        }
    }
}

#[derive(Debug)]
struct Region {
    cache: HashMap<Point, i64>,
    robots: Vec<Point>,
    shelters: Vec<Point>,
    map: Vec<Vec<bool>>,
}

fn parse_region(str: &str) -> Region {
    let mut robots = vec![];
    let mut shelters = vec![];
    let mut map = vec![];
    for (y, line) in str.trim().lines().enumerate() {
        let mut map_line = vec![];
        for (x, cell) in line.chars().enumerate() {
            map_line.push(cell != '#');
            if cell == '@' {
                robots.push(Point {
                    x: x as i64,
                    y: y as i64,
                });
            }
            if cell == 'S' {
                shelters.push(Point {
                    x: x as i64,
                    y: y as i64,
                });
            }
        }
        map.push(map_line);
    }
    Region {
        cache: HashMap::new(),
        robots,
        shelters,
        map,
    }
}

fn parse(str: &str) -> Vec<Region> {
    str.trim().split("\n\n").map(|s| parse_region(s)).collect()
}

fn is_point_valid(region: &Region, point: Point) -> bool {
    let Point { x, y } = point;
    let map = &region.map;
    if x < 0 || x >= map[0].len() as i64 || y < 0 || y >= map.len() as i64 {
        false
    } else if !map[y as usize][x as usize] {
        false
    } else {
        true
    }
}

impl Graph<Point> for Region {
    fn is_done(&self, point: &Point) -> bool {
        self.shelters.contains(point)
    }

    fn neighbors(&mut self, point: &Point) -> Vec<(Point, i64)> {
        vec![
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ]
        .iter()
        .filter_map(|&d| {
            let new_point = point.apply(d);
            if is_point_valid(self, new_point) {
                Some((new_point, 1))
            } else {
                Some((*point, 1))
            }
        })
        .collect()
    }

    fn heuristic(&mut self, _point: &Point) -> i64 {
        0
    }
}
println!("Cache hit");

fn distance_to_shelter(region: &mut Region, robot: Point) -> i64 {
    if let Some(&d) = region.cache.get(&robot) {
        return d;
    }
    let d = a_star(region, robot, false).unwrap();
    region.cache.insert(robot, d);
    d
}

impl Graph<VecPoint> for Region {
    fn is_done(&self, points: &VecPoint) -> bool {
        points
            .points
            .iter()
            .all(|point| self.shelters.contains(&point))
    }

    fn neighbors(&mut self, points: &VecPoint) -> Vec<(VecPoint, i64)> {
        vec![
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ]
        .iter()
        .map(|&d| {
            (
                VecPoint {
                    points: points
                        .points
                        .iter()
                        .map(|&point| {
                            let new_p = point.apply(d);
                            if is_point_valid(self, new_p) {
                                new_p
                            } else {
                                point
                            }
                        })
                        .collect(),
                },
                1,
            )
        })
        .collect()
    }

    fn heuristic(&mut self, points: &VecPoint) -> i64 {
        let distances: Vec<_> = points
            .points
            .iter()
            .map(|&point| distance_to_shelter(self, point))
            .collect();
        // let sum: i64 = distances.iter().sum();
        // let min = distances.iter().min().unwrap();
        let max = distances.iter().max().unwrap();
        *max
        // sum
    }
}

fn distance_to_shelters(region: &mut Region, robots: VecPoint) -> i64 {
    a_star(region, robots, false).unwrap()
}

fn calculate_instructions_part1(region: &mut Region) -> i64 {
    region
        .robots
        .clone()
        .iter()
        .map(|&robot| distance_to_shelter(region, robot))
        .sum()
}

fn calculate_part1(regions: &mut Vec<Region>) -> i64 {
    regions
        .iter_mut()
        .map(|region| calculate_instructions_part1(region))
        .product()
}

fn calculate_instructions_part2(region: &mut Region) -> i64 {
    distance_to_shelters(
        region,
        VecPoint {
            points: region.robots.clone(),
        },
    )
}

fn calculate_part2(regions: &mut [Region]) -> i64 {
    regions
        .iter_mut()
        .map(|region| {
            let x = calculate_instructions_part2(region);
            println!("Region: {x}");
            x
        })
        .product()
}

pub fn solve(str: &str) -> (i64, i64) {
    let mut data = parse(str);
    let part1 = calculate_part1(&mut data);
    let part2 = calculate_part2(&mut data);
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, Self::T)> {
        vec![(Input::File("day10_example"), ())]
    }

    fn real_input(&self) -> (Input, Self::T) {
        (Input::File("day10"), ())
    }

    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>) {
        (Some(31585075200), None)
    }

    fn solve(&self, str: &str, _: Self::T) -> (Self::O, Self::O) {
        solve(str)
    }
}

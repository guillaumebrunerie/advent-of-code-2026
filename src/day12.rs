use std::{collections::HashMap, fmt::Display};

use regex::regex;

use crate::{
    astar::{Graph, a_star},
    runner::{Input, Solver},
};

struct Room {
    name: char,
    mundane: Vec<Vec<bool>>,
    recursive: Vec<Vec<char>>,
}

impl Room {
    fn parse(input: &str) -> Option<Self> {
        let mut iter = input.trim().split("\n\n");

        let name_data = iter.next()?;
        let name_captures = regex!("^Room \"([a-zA-Z0-9])\":$").captures(name_data)?;
        let name = name_captures[1].chars().next()?;

        let recursive_data = iter.next()?;
        let recursive = recursive_data
            .trim()
            .lines()
            .map(|line| line.trim().chars().collect())
            .collect();

        let mundane_data = iter.next()?;
        let mundane = mundane_data
            .trim()
            .lines()
            .map(|line| line.trim().chars().map(|c| c == '.').collect())
            .collect();

        Option::Some(Room {
            name,
            recursive,
            mundane,
        })
    }

    fn mundane_sides(&self) -> Vec<(Point, Direction)> {
        let mut result = vec![];
        let height = self.mundane.len();
        let width = self.mundane[0].len();
        for y in 0..height {
            if self.mundane[y][0] {
                result.push((Point { x: 0, y: y as i64 }, Direction::Left));
            }
            if self.mundane[y][width - 1] {
                result.push((
                    Point {
                        x: (width - 1) as i64,
                        y: y as i64,
                    },
                    Direction::Right,
                ));
            }
        }
        for x in 0..width {
            if self.mundane[0][x] {
                result.push((Point { x: x as i64, y: 0 }, Direction::Up));
            }
            if self.mundane[height - 1][x] {
                result.push((
                    Point {
                        x: x as i64,
                        y: (height - 1) as i64,
                    },
                    Direction::Down,
                ));
            }
        }
        result
    }
}

impl Display for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "### Room '{}'", self.name)?;
        writeln!(f)?;
        writeln!(f, "### Mundane expansion:")?;
        writeln!(f)?;
        for line in &self.mundane {
            for cell in line {
                if *cell {
                    write!(f, "·")?;
                } else {
                    write!(f, "X")?;
                }
            }
            writeln!(f)?;
        }
        writeln!(f)?;
        writeln!(f, "### Recursive expansion:")?;
        writeln!(f)?;
        for line in &self.recursive {
            for cell in line {
                write!(f, "{cell}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

struct Schema {
    rooms: HashMap<char, Room>,
}

impl Schema {
    fn parse(input: &str) -> Option<Self> {
        Option::Some(Schema {
            rooms: HashMap::from_iter(
                input
                    .trim()
                    .split("\n\n\n")
                    .map_while(Room::parse)
                    .map(|r| (r.name, r)),
            ),
        })
    }
}

impl Display for Schema {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (_, room) in &self.rooms {
            writeln!(f, "{room}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct ExpandedRoom {
    room_name: char,
    recursive_expansions: u8,
}

impl ExpandedRoom {
    fn room<'a>(&self, schema: &'a Schema) -> &'a Room {
        schema.rooms.get(&self.room_name).unwrap()
    }

    fn mundane_size(&self, schema: &Schema) -> i64 {
        let room = self.room(schema);
        room.mundane[0].len() as i64
    }

    fn recursive_size(&self, schema: &Schema) -> i64 {
        let room = self.room(schema);
        room.recursive[0].len() as i64
    }

    fn inner_size(&self, schema: &Schema) -> Option<i64> {
        let room = self.room(schema);
        if self.recursive_expansions == 0 {
            Option::None
        } else {
            Option::Some(
                ExpandedRoom {
                    room_name: room.recursive[0][0],
                    recursive_expansions: self.recursive_expansions - 1,
                }
                .full_size(schema),
            )
        }
    }

    fn full_size(&self, schema: &Schema) -> i64 {
        match self.inner_size(schema) {
            Some(inner_size) => self.recursive_size(schema) * inner_size,
            None => self.mundane_size(schema),
        }
    }
}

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

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
enum Side {
    Left,
    Up,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
struct HalfPoint {
    side: Side,
    pos: Point,
}

impl Display for HalfPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.side {
            Side::Left => write!(f, "|{}", self.pos),
            Side::Up => write!(f, "–{}", self.pos),
        }
    }
}

impl HalfPoint {
    fn from(pos: Point, direction: Direction) -> Self {
        match direction {
            Direction::Left => HalfPoint {
                side: Side::Left,
                pos,
            },
            Direction::Right => HalfPoint {
                side: Side::Left,
                pos: pos.apply(direction),
            },
            Direction::Up => HalfPoint {
                side: Side::Up,
                pos,
            },
            Direction::Down => HalfPoint {
                side: Side::Up,
                pos: pos.apply(direction),
            },
        }
    }
}

#[derive(Copy, Clone)]
struct Path {
    from: HalfPoint,
    to: HalfPoint,
    length: i64,
}

impl Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "From {} to {}, length {}",
            self.from, self.to, self.length
        )
    }
}

type Cache = HashMap<ExpandedRoom, Vec<Path>>;

fn find_all_mundane_paths(room: &Room, from: Point) -> Vec<(HalfPoint, i64)> {
    let height = room.mundane.len() as i64;
    let width = room.mundane[0].len() as i64;
    let mut distances: Vec<Vec<_>> = room
        .mundane
        .iter()
        .map(|line| line.iter().map(|_| 0).collect())
        .collect();
    let mut to_visit = vec![from];
    let mut distance = 1;
    distances[from.y as usize][from.x as usize] = 1;
    while to_visit.len() > 0 {
        distance += 1;
        let mut next_to_visit = vec![];
        for pos in to_visit {
            for d in [
                Direction::Left,
                Direction::Right,
                Direction::Up,
                Direction::Down,
            ] {
                let next_point = pos.apply(d);
                let Point { x, y } = next_point;
                if x < 0 || x >= width || y < 0 || y >= height {
                    continue;
                }
                if !room.mundane[y as usize][x as usize] {
                    continue;
                }
                if distances[y as usize][x as usize] > 0 {
                    continue;
                }
                if next_to_visit.contains(&next_point) {
                    continue;
                }
                distances[y as usize][x as usize] = distance;
                next_to_visit.push(next_point);
            }
        }
        to_visit = next_to_visit;
    }

    room.mundane_sides()
        .iter()
        .filter_map(|&(pos, direction)| {
            let Point { x, y } = pos;
            let d = distances[y as usize][x as usize];
            if pos != from && d > 0 {
                Option::Some((HalfPoint::from(pos, direction), d))
            } else {
                Option::None
            }
        })
        .collect()
}

struct RoomData<'a> {
    schema: &'a Schema,
    cache: &'a mut Cache,
    expanded_room: ExpandedRoom,
}

struct HalfPointInRoom<'a> {
    schema: &'a Schema,
    cache: &'a mut Cache,
    expanded_room: ExpandedRoom,
    to: HalfPoint,
}

impl<'a> HalfPointInRoom<'a> {
    fn stuff(&mut self, x: i64, y: i64, side: Side, pos: Point) -> Vec<(HalfPoint, i64)> {
        let inner_size = self.expanded_room.inner_size(&self.schema).unwrap();
        self.expanded_room
            .at(self.schema, x, y)
            .get_paths_from(self.schema, self.cache, HalfPoint { side, pos })
            .iter()
            .map(|&(hp, l)| {
                (
                    HalfPoint {
                        side: hp.side,
                        pos: Point {
                            x: x * inner_size + hp.pos.x,
                            y: y * inner_size + hp.pos.y,
                        },
                    },
                    l,
                )
            })
            .collect()
    }
}

impl<'a> Graph<HalfPoint> for HalfPointInRoom<'a> {
    fn is_done(&self, state: &HalfPoint) -> bool {
        *state == self.to
    }

    fn neighbors(&mut self, state: &HalfPoint) -> Vec<(HalfPoint, i64)> {
        let size = self.expanded_room.recursive_size(&self.schema);
        let inner_size = self.expanded_room.inner_size(&self.schema).unwrap();
        let mut result = vec![];
        let x = state.pos.x / inner_size;
        let y = state.pos.y / inner_size;
        let inner_x = state.pos.x - x * inner_size;
        let inner_y = state.pos.y - y * inner_size;
        match state.side {
            Side::Left => {
                if x < size {
                    result.append(&mut self.stuff(x, y, Side::Left, Point { x: 0, y: inner_y }));
                }
                if x > 0 {
                    result.append(&mut self.stuff(
                        x - 1,
                        y,
                        Side::Left,
                        Point {
                            x: inner_size,
                            y: inner_y,
                        },
                    ));
                }
            }
            Side::Up => {
                if y < size {
                    result.append(&mut self.stuff(x, y, Side::Up, Point { x: inner_x, y: 0 }));
                }
                if y > 0 {
                    result.append(&mut self.stuff(
                        x,
                        y - 1,
                        Side::Up,
                        Point {
                            x: inner_x,
                            y: inner_size,
                        },
                    ));
                }
            }
        }
        result
    }

    fn heuristic(&mut self, _: &HalfPoint) -> i64 {
        0
    }
}

impl ExpandedRoom {
    fn at(self, schema: &Schema, x: i64, y: i64) -> Self {
        let room_name = self.room(schema).recursive[y as usize][x as usize];
        ExpandedRoom {
            room_name,
            recursive_expansions: self.recursive_expansions - 1,
        }
    }

    fn get_all_sides(self, schema: &Schema, cache: &mut Cache) -> Vec<HalfPoint> {
        let mut result = vec![];
        for direction in [
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ] {
            for point in self.get_sides_at(schema, cache, direction) {
                if !result.contains(&point) {
                    result.push(point);
                }
            }
        }
        result
    }

    fn get_sides_at(
        self,
        schema: &Schema,
        cache: &mut Cache,
        direction: Direction,
    ) -> Vec<HalfPoint> {
        let room = self.room(schema);
        let size = room.recursive.len();
        let inner_size = self.inner_size(schema).unwrap();
        (0..size)
            .flat_map(|k| {
                let (x, y) = match direction {
                    Direction::Left => (0, k),
                    Direction::Right => (size - 1, k),
                    Direction::Up => (k, 0),
                    Direction::Down => (k, size - 1),
                };
                self.at(schema, x as i64, y as i64)
                    .get_filtered_sides_at(schema, cache, direction)
                    .iter()
                    .map(|&hp| HalfPoint {
                        side: hp.side,
                        pos: Point {
                            x: hp.pos.x + (x as i64) * inner_size,
                            y: hp.pos.y + (y as i64) * inner_size,
                        },
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn get_filtered_sides_at(
        self,
        schema: &Schema,
        cache: &mut Cache,
        direction: Direction,
    ) -> Vec<HalfPoint> {
        let mut result = vec![];
        for path in self.get_all_paths(schema, cache) {
            for point in [path.from, path.to] {
                if result.contains(&point) {
                    continue;
                }
                if match direction {
                    Direction::Left => point.side == Side::Up || point.pos.x > 0,
                    Direction::Right => point.side == Side::Up || point.pos.x == 0,
                    Direction::Up => point.side == Side::Left || point.pos.y > 0,
                    Direction::Down => point.side == Side::Left || point.pos.y == 0,
                } {
                    continue;
                }
                result.push(point);
            }
        }
        result
    }

    fn get_paths_from(
        self,
        schema: &Schema,
        cache: &mut Cache,
        from: HalfPoint,
    ) -> Vec<(HalfPoint, i64)> {
        self.get_all_paths(schema, cache)
            .into_iter()
            .filter_map(|path| {
                if path.from == from {
                    Option::Some((path.to, path.length))
                } else {
                    Option::None
                }
            })
            .collect()
    }

    fn get_all_paths(self, schema: &Schema, cache: &mut Cache) -> Vec<Path> {
        if let Some(cached_paths) = cache.get(&self) {
            return cached_paths.clone();
        }

        let Some(room) = schema.rooms.get(&self.room_name) else {
            panic!("Could not find room");
        };

        let mut paths = vec![];
        if self.recursive_expansions == 0 {
            for (side_p, side_d) in room.mundane_sides() {
                for (to, length) in find_all_mundane_paths(&room, side_p) {
                    paths.push(Path {
                        from: HalfPoint::from(side_p, side_d),
                        to,
                        length,
                    })
                }
            }
        } else {
            let sides: Vec<HalfPoint> = self.get_all_sides(schema, cache);
            for &from in &sides {
                for &to in &sides {
                    if to == from {
                        continue;
                    }
                    let mut graph = HalfPointInRoom {
                        schema,
                        cache,
                        expanded_room: self,
                        to,
                    };
                    let Some(distance) = a_star(&mut graph, from, false) else {
                        continue;
                    };
                    paths.push(Path {
                        from,
                        to,
                        length: distance,
                    });
                }
            }
        }

        cache.insert(self, paths.clone());
        paths
    }
}

pub fn solve(str: &str) -> (i64, i64) {
    let schema = Schema::parse(str).unwrap();
    let mut cache = HashMap::new();
    let initial_room = ExpandedRoom {
        room_name: 'T',
        recursive_expansions: 9,
    };
    let paths = initial_room.get_all_paths(&schema, &mut cache);
    // for path in &paths {
    //     println!("{path}")
    // }
    let part1 = paths[0].length - 1;
    let part2 = 0;
    (part1, part2)
}

/******************************************************************************/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, Self::T)> {
        vec![(Input::File("day12_example"), ())]
    }

    fn real_input(&self) -> (Input, Self::T) {
        (Input::File("day12"), ())
    }

    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>) {
        (Some(912703869929728), Some(0))
    }

    fn solve(&self, str: &str, _: Self::T) -> (Self::O, Self::O) {
        solve(str)
    }
}

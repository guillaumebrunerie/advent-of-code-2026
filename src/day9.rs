use std::fmt::{Display, Formatter};

use crate::runner::{Input, Solver};

#[derive(Debug, Clone, Copy, PartialEq)]
enum TraceType {
    UD, // |
    LR, // -
    DR, // F
    LD, // 7
    UR, // L
    LU, // J
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    const ALL: [Self; 4] = [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ];

    fn opposite(self) -> Direction {
        match self {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
        }
    }
}

#[derive(Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn from(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn apply(self, direction: Direction) -> Self {
        let Self { x, y } = self;
        match direction {
            Direction::Left => Self::from(x - 1, y),
            Direction::Right => Self::from(x + 1, y),
            Direction::Up => Self::from(x, y - 1),
            Direction::Down => Self::from(x, y + 1),
        }
    }
}

impl TraceType {
    const ALL: [Self; 6] = [Self::UD, Self::LR, Self::DR, Self::LD, Self::UR, Self::LU];

    fn parse(c: char) -> Self {
        match c {
            '|' => Self::UD,
            '-' => Self::LR,
            'F' => Self::DR,
            '7' => Self::LD,
            'L' => Self::UR,
            'J' => Self::LU,
            _ => panic!("Invalid character {c}"),
        }
    }

    fn from(left: bool, right: bool, up: bool, down: bool) -> Self {
        match (left, right, up, down) {
            (false, false, true, true) => Self::UD,
            (true, true, false, false) => Self::LR,
            (false, true, false, true) => Self::DR,
            (true, false, false, true) => Self::LD,
            (false, true, true, false) => Self::UR,
            (true, false, true, false) => Self::LU,
            _ => panic!("Invalid arguments to from: {left}, {right}, {up}, {down}"),
        }
    }

    fn base_print_time(self) -> i64 {
        match self {
            Self::UD => 2,
            Self::LR => 3,
            Self::DR => 5,
            Self::LD => 7,
            Self::UR => 11,
            Self::LU => 13,
        }
    }

    fn sides(self) -> [Direction; 2] {
        match self {
            Self::UD => [Direction::Up, Direction::Down],
            Self::LR => [Direction::Left, Direction::Right],
            Self::DR => [Direction::Down, Direction::Right],
            Self::LD => [Direction::Left, Direction::Down],
            Self::UR => [Direction::Up, Direction::Right],
            Self::LU => [Direction::Left, Direction::Up],
        }
    }

    fn other_sides(self) -> [Direction; 2] {
        match self {
            Self::UD => [Direction::Left, Direction::Right],
            Self::LR => [Direction::Up, Direction::Down],
            Self::DR => [Direction::Up, Direction::Left],
            Self::LD => [Direction::Right, Direction::Up],
            Self::UR => [Direction::Down, Direction::Left],
            Self::LU => [Direction::Right, Direction::Down],
        }
    }

    fn connects(self, direction: Direction) -> bool {
        self.sides().contains(&direction)
    }
}

impl Display for TraceType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match *self {
            TraceType::UD => write!(f, "|"),
            TraceType::LR => write!(f, "-"),
            TraceType::DR => write!(f, "F"),
            TraceType::LD => write!(f, "7"),
            TraceType::UR => write!(f, "L"),
            TraceType::LU => write!(f, "J"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cell {
    Obstruction,
    DamagedTrace,
    Trace(TraceType),
}

impl Cell {
    fn parse(c: char) -> Self {
        match c {
            '#' => Cell::Obstruction,
            '.' => Cell::DamagedTrace,
            _ => Cell::Trace(TraceType::parse(c)),
        }
    }

    fn connects(self, direction: Direction) -> Option<bool> {
        match self {
            Cell::Obstruction => Some(false),
            Cell::DamagedTrace => None,
            Cell::Trace(t) => Some(t.connects(direction)),
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match *self {
            Cell::Obstruction => write!(f, "#"),
            Cell::DamagedTrace => write!(f, "."),
            Cell::Trace(trace_type) => write!(f, "{trace_type}"),
        }
    }
}

struct Circuit {
    circuit: Vec<Vec<Cell>>,
    colors: Vec<Vec<i64>>,
}

impl Circuit {
    fn at(&self, pos: Point) -> Cell {
        let Some(line) = self.circuit.get(pos.y as usize) else {
            return Cell::Obstruction;
        };
        let Some(cell) = line.get(pos.x as usize) else {
            return Cell::Obstruction;
        };
        *cell
    }

    fn color_at(&self, pos: Point) -> i64 {
        let Some(line) = self.colors.get(pos.y as usize) else {
            return 0;
        };
        let Some(color) = line.get(pos.x as usize) else {
            return 0;
        };
        *color
    }

    fn new_color(&self) -> i64 {
        self.colors
            .iter()
            .map(|line| line.iter().max().unwrap())
            .max()
            .unwrap()
            + 1
    }

    fn set(&mut self, x: usize, y: usize, cell: Cell) {
        self.circuit[y][x] = cell;
    }

    fn set_color(&mut self, pos: Point, color: i64) {
        let old_color = self.color_at(pos);
        self.colors[pos.y as usize][pos.x as usize] = color;
        if old_color != 0 {
            self.replace_color(old_color, color);
        }
    }

    fn replace_color(&mut self, color_from: i64, color_to: i64) {
        for line in self.colors.iter_mut() {
            for color in line.iter_mut() {
                if *color == color_from {
                    *color = color_to
                }
            }
        }
    }

    fn calculate_print_time(&self) -> i64 {
        let mut result = 0;
        for (y, line) in self.circuit.iter().enumerate() {
            for (x, cell) in line.iter().enumerate() {
                let Cell::Trace(trace_type) = cell else {
                    continue;
                };
                result += trace_type.base_print_time() * (1 + (y as i64) + (x as i64) * 1000);
            }
        }
        result
    }
}

impl Display for Circuit {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for line in &self.circuit {
            for cell in line {
                write!(f, "{cell}")?;
            }
            write!(f, "\n")?;
        }
        for line in &self.colors {
            for color in line {
                write!(f, "{color:-4} ")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

fn parse(str: &str) -> Circuit {
    let circuit: Vec<Vec<_>> = str
        .trim()
        .lines()
        .map(|s| s.chars().map(|c| Cell::parse(c)).collect())
        .collect();

    let colors = circuit
        .iter()
        .map(|line| line.iter().map(|_| 0).collect())
        .collect();

    let mut result = Circuit {
        circuit: circuit.clone(),
        colors,
    };

    let mut current_color = 1;
    for (y, line) in circuit.iter().enumerate() {
        for (x, cell) in line.iter().enumerate() {
            if let Cell::Trace(trace_type) = cell {
                let [from, to] = trace_type.sides();
                let pos = Point::from(x as i64, y as i64);
                result.set_color(pos, current_color);
                result.set_color(pos.apply(from), current_color);
                result.set_color(pos.apply(to), current_color);
                current_color += 1;
            }
        }
    }

    result
}

fn improve_once(circuit: &mut Circuit, is_part2: bool) -> bool {
    let mut did_something = false;
    let height = circuit.circuit.len();
    let width = circuit.circuit[0].len();
    for y in 0..height {
        for x in 0..width {
            let cell = circuit.circuit[y][x];
            if cell != Cell::DamagedTrace {
                continue;
            }
            let pos = Point {
                x: x as i64,
                y: y as i64,
            };

            let mut must_connect = None;
            let mut possible_connections = vec![];
            let possible_directions: Vec<_> = Direction::ALL
                .into_iter()
                .filter(|&d| circuit.at(pos.apply(d)).connects(d.opposite()) != Some(false))
                .collect();
            if possible_directions.len() == 2 {
                must_connect = TraceType::ALL.into_iter().find(|&trace_type| {
                    let [from, to] = trace_type.sides();
                    possible_directions.contains(&from) && possible_directions.contains(&to)
                })
            } else {
                for trace_type in TraceType::ALL {
                    let [from, to] = trace_type.sides();
                    let [other1, other2] = trace_type.other_sides();
                    let from_c = circuit.at(pos.apply(from)).connects(from.opposite());
                    let to_c = circuit.at(pos.apply(to)).connects(to.opposite());
                    if from_c == Some(true) && to_c == Some(true) {
                        must_connect = Some(trace_type)
                    }
                    let other1_c = circuit.at(pos.apply(other1)).connects(other1.opposite());
                    let other2_c = circuit.at(pos.apply(other2)).connects(other2.opposite());
                    if from_c != Some(false)
                        && to_c != Some(false)
                        && other1_c != Some(true)
                        && other2_c != Some(true)
                    {
                        let color_from = circuit.color_at(pos.apply(from));
                        let color_to = circuit.color_at(pos.apply(to));
                        if !(is_part2 && color_from != 0 && color_to != 0 && color_from == color_to)
                        {
                            possible_connections.push(trace_type);
                        }
                    }
                }
            }
            if possible_connections.len() == 1 {
                must_connect = Some(possible_connections[0]);
            }
            if let Some(trace_type) = must_connect {
                did_something = true;
                circuit.set(x, y, Cell::Trace(trace_type));
                if is_part2 {
                    let [from, to] = trace_type.sides();
                    let color = circuit.new_color();
                    circuit.set_color(pos, color);
                    circuit.set_color(pos.apply(to), color);
                    circuit.set_color(pos.apply(from), color);
                }
            }
        }
    }
    did_something
}

pub fn solve(str: &str) -> (i64, i64) {
    let mut circuit = parse(str);
    while improve_once(&mut circuit, false) {}
    let part1 = circuit.calculate_print_time();

    let mut circuit = parse(str);
    while improve_once(&mut circuit, true) {}
    let part2 = circuit.calculate_print_time();
    (part1, part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = i64;
    type T = ();
    fn test_input(&self) -> Vec<(Input, Self::T)> {
        vec![
            (
                Input::Str(
                    "\
...#..
......
F...F.
L..7..
......
...#..",
                ),
                (),
            ),
            (
                Input::Str(
                    "\
F-7
|#|
L-J",
                ),
                (),
            ),
            (
                Input::Str(
                    "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
                ),
                (),
            ),
        ]
    }

    fn real_input(&self) -> (Input, Self::T) {
        (Input::File("day9"), ())
    }

    fn expected_result(&self) -> (Option<Self::O>, Option<Self::O>) {
        (Some(7949369805), Some(8699156735))
    }

    fn solve(&self, str: &str, _: Self::T) -> (Self::O, Self::O) {
        solve(str)
    }
}

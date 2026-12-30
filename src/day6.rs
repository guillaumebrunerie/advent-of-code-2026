use std::collections::{HashMap, HashSet};

use crate::runner::{Input, Solver};

#[derive(Debug)]
struct Connection {
    from: i64,
    to: Vec<i64>,
}

impl Connection {
    fn parse(input: &str) -> Self {
        let mut parts = input.split("-");
        let from_str = parts.next().unwrap();
        let from = from_str.parse().unwrap();
        let to_str = parts.next().unwrap();
        let to_parts = to_str.split(",");
        let to = to_parts.map(|p| p.parse().unwrap()).collect();
        Self { from, to }
    }
}

fn parse(str: &str) -> Vec<Connection> {
    str.trim().lines().map(|s| Connection::parse(s)).collect()
}

type T = ((i64, i64), (i64, i64), (i64, i64), i64);

pub fn solve(str: &str, ((e_x1, e_y1), (e_x2, e_y2), (e_x3, e_y3), id): T) -> (String, String) {
    let data = parse(str);

    let mut total_graph = HashMap::<i64, HashSet<i64>>::new();
    for Connection { from, to } in data {
        let e = total_graph.entry(from).or_default();
        for v in &to {
            e.insert(*v);
        }
        for v in &to {
            let e2 = total_graph.entry(*v).or_default();
            e2.insert(from);
        }
    }

    let corners: Vec<i64> = total_graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    fn calculate_distances(
        from: i64,
        total_graph: &HashMap<i64, HashSet<i64>>,
    ) -> HashMap<i64, i64> {
        let mut distances = HashMap::new();
        let mut to_visit = vec![];
        distances.insert(from, 0);
        to_visit.push(from);
        while to_visit.len() > 0 {
            let next = to_visit.pop().unwrap();
            let d = *distances.get(&next).unwrap();
            for nn in total_graph.get(&next).unwrap() {
                let old_d = distances.get(&nn);
                if old_d.is_none_or(|k| *k > d + 1) {
                    let new_d = old_d.map_or(d + 1, |k| i64::min(*k, d + 1));
                    distances.insert(*nn, new_d);
                    to_visit.push(*nn);
                }
            }
        }
        return distances;
    }

    fn distance(from: i64, to: i64, total_graph: &HashMap<i64, HashSet<i64>>) -> i64 {
        println!("Calculating distance from {from} to {to}");
        if from == to {
            return 0;
        }
        let mut distances = HashMap::new();
        let mut to_visit = vec![];
        distances.insert(from, 0);
        to_visit.push(from);
        while to_visit.len() > 0 {
            let next = to_visit.pop().unwrap();
            let d = *distances.get(&next).unwrap();
            for nn in total_graph.get(&next).unwrap() {
                let old_d = distances.get(&nn);
                if old_d.is_none_or(|k| *k > d + 1) {
                    let new_d = old_d.map_or(d + 1, |k| i64::min(*k, d + 1));
                    distances.insert(*nn, new_d);
                    to_visit.push(*nn);
                }
            }
        }
        return *distances.get(&to).unwrap();
    }

    let corners_distances: Vec<_> = corners
        .iter()
        .map(|&c| calculate_distances(c, &total_graph))
        .collect();

    let mut equidistant = total_graph.iter().filter(|(k, _)| {
        HashSet::<i64>::from_iter(corners_distances.iter().map(|cd| *cd.get(*k).unwrap())).len()
            == 1
    });
    let part1 = *(equidistant.next().unwrap().0);

    let first_corner = corners[0];
    let size = *(1..4)
        .map(|i| corners_distances[i].get(&first_corner).unwrap())
        .min()
        .unwrap();

    let get_distance = |from: usize, to: i64| *corners_distances[from].get(&to).unwrap();

    let mut part2 = String::new();
    for (i, _bottom_left) in corners.iter().enumerate() {
        for (j, bottom_right) in corners.iter().enumerate() {
            if get_distance(i, *bottom_right) != size {
                continue;
            }
            for (k, top_left) in corners.iter().enumerate() {
                if get_distance(i, *top_left) != size || j == k {
                    continue;
                }
                let x1 = (get_distance(i, 1) + get_distance(k, 1) - size) / 2;
                let y1 = (get_distance(i, 1) + get_distance(j, 1) - size) / 2;
                let offset_x = e_x1 - x1;
                let offset_y = e_y1 - y1;
                let x2 = (get_distance(i, 2) + get_distance(k, 2) - size) / 2 + offset_x;
                let y2 = (get_distance(i, 2) + get_distance(j, 2) - size) / 2 + offset_y;
                let x3 = (get_distance(i, 3) + get_distance(k, 3) - size) / 2 + offset_x;
                let y3 = (get_distance(i, 3) + get_distance(j, 3) - size) / 2 + offset_y;
                if x2 == e_x2 && y2 == e_y2 && x3 == e_x3 && y3 == e_y3 {
                    let x = (get_distance(i, id) + get_distance(k, id) - size) / 2 + offset_x;
                    let y = (get_distance(i, id) + get_distance(j, id) - size) / 2 + offset_y;
                    if part2 == "" {
                        part2 = format!("{},{}", x, y)
                    }
                }
            }
        }
    }

    (part1.to_string(), part2)
}

/**/

pub struct S {}

impl Solver for S {
    type O = String;
    type T = T;
    fn test_input(&self) -> Vec<(Input, T)> {
        vec![(
            Input::Str(
                "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
            ),
            ((11, 20), (10, 22), (12, 20), 7),
        )]
    }

    fn real_input(&self) -> (Input, T) {
        (Input::File("day6"), ((47, 30), (29, 59), (56, 35), 2026))
    }

    fn expected_result(&self) -> (Option<String>, Option<String>) {
        (Some(String::from("538")), Some(String::from("41,52")))
    }

    fn solve(&self, str: &str, additional_data: T) -> (String, String) {
        solve(str, additional_data)
    }
}

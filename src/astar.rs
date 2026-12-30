use std::{collections::HashMap, fmt::Display, hash::Hash};

pub trait Graph<S> {
    fn is_done(&self, state: &S) -> bool;
    fn neighbors(&mut self, state: &S) -> Vec<(S, i64)>;
    fn heuristic(&mut self, state: &S) -> i64;
}

struct PriorityQueue<S: PartialEq> {
    elements: Vec<(S, i64)>,
}

impl<S: PartialEq> PriorityQueue<S> {
    fn new() -> Self {
        Self { elements: vec![] }
    }

    fn pop(&mut self) -> Option<S> {
        self.elements.pop().map(|e| e.0)
    }

    fn add_or_insert(&mut self, element: S, priority: i64) {
        self.elements.retain(|(e, _)| *e != element);
        self.elements.push((element, priority));
        self.elements.sort_by_key(|e| -e.1);
    }
}

pub fn a_star<S: Clone + PartialEq + Hash + Eq + Display, G: Graph<S>>(
    graph: &mut G,
    state: S,
    debug: bool,
) -> Option<i64> {
    let mut next_states = PriorityQueue::new();
    let mut distances = HashMap::new();
    next_states.add_or_insert(state.clone(), graph.heuristic(&state));
    distances.insert(state.clone(), 0);
    loop {
        let Some(state) = next_states.pop() else {
            return Option::None;
        };
        let distance = *distances.get(&state).unwrap();
        if graph.is_done(&state) {
            return Option::Some(distance);
        }
        if debug {
            println!(
                "heuristic: {}, node: {state}, distance: {distance}, visited {} states",
                distance + graph.heuristic(&state),
                distances.len()
            );
        }
        for (new_state, weight) in graph.neighbors(&state) {
            let new_distance = distance + weight;
            if distances.get(&new_state).is_none_or(|&d| d > new_distance) {
                next_states.add_or_insert(
                    new_state.clone(),
                    new_distance + graph.heuristic(&new_state),
                );
                distances.insert(new_state.clone(), new_distance);
            }
        }
    }
}

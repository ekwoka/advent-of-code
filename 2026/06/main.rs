//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

use std::collections::HashMap;
use std::collections::HashSet;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> usize {
    let mut all_connections = HashMap::<usize, Vec<usize>>::new();
    input.lines().map(Connection::from).for_each(|conn| {
        let from_conns = all_connections.entry(conn.from).or_default();
        conn.to.iter().for_each(|id| from_conns.push(*id));
        for id in conn.to.iter() {
            all_connections.entry(*id).or_default().push(conn.from);
        }
    });
    let width: usize = all_connections.iter().count().isqrt();
    let height = width.div_ceil(2);
    let mut grid = vec![vec![0usize; width]; height];

    let start = all_connections
        .iter()
        .find(|(_, v)| v.len() == 2)
        .unwrap()
        .0;
    grid[0][0] = *start;
    let mut visited = HashSet::from([*start]);
    for (i, id) in all_connections.get(start).unwrap().iter().enumerate() {
        let mut marker = 1;
        let mut current = id;
        while marker < (if i == 0 { width } else { height }) {
            visited.insert(*current);
            if i == 0 {
                grid[0][marker] = *current;
            } else {
                grid[marker][0] = *current;
            }
            marker += 1;

            let next = all_connections
                .get(current)
                .unwrap()
                .iter()
                .filter(|id| !visited.contains(id))
                .find(|id| all_connections.get(id).unwrap().len() < 4)
                .unwrap();
            current = next;
        }
    }
    for y in 0..height - 1 {
        for x in 1..width {
            let id = grid[y][x];
            let below = all_connections
                .get(&id)
                .unwrap()
                .iter()
                .find(|id| !visited.contains(id))
                .unwrap();
            visited.insert(*below);
            if y + 2 == height && x + 1 == height {
                return *below;
            }
            grid[y + 1][x] = *below;
        }
    }

    0
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> String {
    let mut all_connections = HashMap::<usize, Vec<usize>>::new();
    input.lines().map(Connection::from).for_each(|conn| {
        let from_conns = all_connections.entry(conn.from).or_default();
        conn.to.iter().for_each(|id| from_conns.push(*id));
        for id in conn.to.iter() {
            all_connections.entry(*id).or_default().push(conn.from);
        }
    });
    let width: usize = all_connections.iter().count().isqrt();
    let mut grid = vec![vec![0usize; width]; width];

    let start = all_connections
        .iter()
        .find(|(_, v)| v.len() == 2)
        .unwrap()
        .0;

    grid[0][0] = *start;
    let mut visited = HashSet::from([*start]);
    for (i, id) in all_connections.get(start).unwrap().iter().enumerate() {
        let mut marker = 1;
        let mut current = id;
        while marker < width {
            visited.insert(*current);
            if i == 0 {
                grid[0][marker] = *current;
            } else {
                grid[marker][0] = *current;
            }
            marker += 1;

            let next = all_connections
                .get(current)
                .unwrap()
                .iter()
                .filter(|id| !visited.contains(id))
                .find(|id| all_connections.get(id).unwrap().len() < 4)
                .unwrap();
            current = next;
        }
    }
    let mut one: Option<(usize, usize)> = None;
    let mut two: Option<(usize, usize)> = None;
    let mut three: Option<(usize, usize)> = None;
    let mut target: Option<(usize, usize)> = None;
    for y in 0..width - 1 {
        for x in 1..width {
            let id = grid[y][x];
            if id == 1 {
                let _ = one.insert((y, x));
            }
            if id == 2 {
                let _ = two.insert((y, x));
            }
            if id == 3 {
                let _ = three.insert((y, x));
            }
            if id == 2026 {
                let _ = target.insert((y, x));
            }
            if one.is_some() && two.is_some() && three.is_some() && target.is_some() {
                break;
            }
            let below = all_connections
                .get(&id)
                .unwrap()
                .iter()
                .find(|id| !visited.contains(id))
                .unwrap();
            visited.insert(*below);
            grid[y + 1][x] = *below;
        }
    }
    let one_target = (47, 30);
    let two_target = (29, 59);
    let three_target = (56, 35);
    let one_two_offset = (one_target.0 - two_target.0, one_target.1 - two_target.1);
    let one_three_offset = (one_target.0 - three_target.0, one_target.1 - three_target.1);

    for flip in 0..3 {
        let mut one = one.clone().unwrap();
        let mut two = two.clone().unwrap();
        let mut three = three.clone().unwrap();
        let mut target = target.clone().unwrap();
        match flip {
            1 => {
                one.0 = width - 1 - one.0;
                two.0 = width - 1 - two.0;
                three.0 = width - 1 - three.0;
                target.0 = width - 1 - target.0;
            }
            2 => {
                one.1 = width - 1 - one.1;
                two.1 = width - 1 - two.1;
                three.1 = width - 1 - three.1;
                target.1 = width - 1 - target.1;
            }
            _ => {}
        }
        for rotate in 0..4 {
            match rotate {
                1 => {
                    one = (one.1, width - 1 - one.0);
                    two = (two.1, width - 1 - two.0);
                    three = (three.1, width - 1 - three.0);
                    target = (target.1, width - 1 - target.0);
                }
                2 => {
                    one = (width - 1 - one.1, width - 1 - one.0);
                    two = (width - 1 - two.1, width - 1 - two.0);
                    three = (width - 1 - three.1, width - 1 - three.0);
                    target = (width - 1 - target.1, width - 1 - target.0);
                }
                3 => {
                    one = (width - 1 - one.1, one.0);
                    two = (width - 1 - two.1, two.0);
                    three = (width - 1 - three.1, three.0);
                    target = (width - 1 - target.1, target.0);
                }
                _ => {}
            }
            if (one.0 as i32 - two.0 as i32, one.1 as i32 - two.1 as i32) == one_two_offset
                && (one.0 as i32 - three.0 as i32, one.1 as i32 - three.1 as i32)
                    == one_three_offset
            {
                let adjustment = (one_target.0 - one.0 as i32, one_target.1 - one.1 as i32);
                return format!(
                    "{},{}",
                    target.0 as i32 + adjustment.0,
                    target.1 as i32 + adjustment.1
                );
            }
        }
    }

    "0,0".to_string()
}

#[derive(Clone, Debug)]
struct Connection {
    from: usize,
    to: Vec<usize>,
}

impl From<&str> for Connection {
    fn from(input: &str) -> Connection {
        let (from, to) = input.split_once('-').unwrap();
        Connection {
            from: from.parse().unwrap(),
            to: to.split(',').filter_map(|s| s.parse().ok()).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-06.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 246));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-06.txt").trim();
        b.iter(move || assert_eq!(part_two(input), "46,38".to_string()));
    }
}

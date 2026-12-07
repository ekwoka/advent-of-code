//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

#[path = "../../utils/main.rs"]
mod utils;

use utils::*;
use wasm_bindgen::prelude::*;
// use regex::regex;
use std::collections::HashMap;
// use std::collections::HashSet;
// use std::collections::VecDeque;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> String {
    let mut all_instructions = input
        .lines()
        .map(Instruction::from)
        .map(|instruction| (instruction.id.clone(), instruction))
        .collect::<HashMap<String, Instruction>>();
    let shovel_location = all_instructions.resolve("SHOVEL".to_string()).unwrap();
    format!("{},{}", shovel_location.x, shovel_location.y)
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> String {
    let mut known_coords = HashMap::<String, Equation>::new();
    for (_, mut row) in input
        .lines()
        .map(Instruction::from)
        .map(|instruction| (instruction.id.clone(), Equation::from(instruction)))
    {
        for (node, other) in &known_coords {
            if let Some(f) = row
                .coefficients
                .get(node)
                .copied()
                .filter(|f| f.abs() >= 1e-9)
            {
                for (k, v) in &other.coefficients {
                    *row.coefficients.entry(k.clone()).or_insert(0.0) -= v * f;
                }
                row.pos.0 -= other.pos.0 * f;
                row.pos.1 -= other.pos.1 * f;
            }
        }
        if let Some((node, c1)) = row
            .coefficients
            .iter()
            .find(|(_, v)| v.abs() >= 1e-9)
            .map(|(k, v)| (k.clone(), *v))
        {
            {
                for v in row.coefficients.values_mut() {
                    *v /= c1;
                }
                row.pos.0 /= c1;
                row.pos.1 /= c1;
            }
            for other in known_coords.values_mut() {
                if let Some(f) = other
                    .coefficients
                    .get(&node)
                    .copied()
                    .filter(|f| f.abs() >= 1e-9)
                {
                    for (k, v) in &row.coefficients {
                        *other.coefficients.entry(k.clone()).or_insert(0.0) -= v * f;
                    }
                    other.pos.0 -= row.pos.0 * f;
                    other.pos.1 -= row.pos.1 * f;
                }
            }
            known_coords.insert(node, row);
        }
    }
    let barrel_location = known_coords.get("X").unwrap().pos;
    format!("{},{}", barrel_location.0, barrel_location.1)
}

#[derive(Clone, Debug)]
struct Equation {
    coefficients: HashMap<String, f32>,
    pos: (f32, f32),
}

impl From<Instruction> for Equation {
    fn from(instruction: Instruction) -> Equation {
        match instruction.construct.clone() {
            CoordInstruct::At(x, y) => Equation {
                coefficients: [(instruction.id.clone(), 1.0)].into(),
                pos: (x as f32, y as f32),
            },
            CoordInstruct::From(a, offset) => Equation {
                coefficients: [(instruction.id.clone(), 1.0), (a.clone(), -1.0)].into(),
                pos: (offset.x as f32, offset.y as f32),
            },
            CoordInstruct::Between(a, b) => Equation {
                coefficients: [
                    (instruction.id.clone(), 2.0),
                    (a.clone(), -1.0),
                    (b.clone(), -1.0),
                ]
                .into(),
                pos: (0.0, 0.0),
            },
        }
    }
}

#[derive(Clone, Debug)]
struct Instruction {
    id: String,
    construct: CoordInstruct,
    resolved: Option<Vec2>,
}

impl From<&str> for Instruction {
    fn from(input: &str) -> Instruction {
        let (id, path) = input.split_once(' ').unwrap();
        let construct = match path.chars().nth(3) {
            Some('a') => {
                let (x, y) = path.split(' ').last().unwrap().split_once(',').unwrap();
                CoordInstruct::At(x.parse().unwrap(), y.parse().unwrap())
            }
            Some('b') => {
                let (a, b) = path
                    .strip_prefix("is between ")
                    .unwrap()
                    .split_once(" and ")
                    .unwrap();
                CoordInstruct::Between(a.to_string(), b.to_string())
            }
            _ => {
                let (offset, from) = path
                    .strip_prefix("is ")
                    .unwrap()
                    .split_once(" from ")
                    .unwrap();
                let (x, y) = offset.split_once(',').unwrap();
                CoordInstruct::From(
                    from.to_string(),
                    Vec2::new(x.parse().unwrap(), y.parse().unwrap()),
                )
            }
        };
        Instruction {
            id: id.to_string(),
            construct,
            resolved: None,
        }
    }
}

#[derive(Clone, Debug)]
enum CoordInstruct {
    At(i32, i32),
    From(String, Vec2),
    Between(String, String),
}

impl Instruction {
    fn resolve(&mut self, all: &mut HashMap<String, Instruction>) -> Vec2 {
        if self.resolved.is_some() {
            self.resolved.clone().unwrap()
        } else {
            match self.construct {
                CoordInstruct::At(ref x, ref y) => {
                    let resolved = Vec2::new(*x, *y);
                    self.resolved = Some(resolved.clone());
                    resolved
                }
                CoordInstruct::From(ref id, ref offset) => {
                    let resolved = all.resolve(id.to_string()).unwrap() + offset.clone();
                    self.resolved = Some(resolved.clone());
                    resolved
                }
                CoordInstruct::Between(ref a, ref b) => {
                    let a = all.resolve(a.to_string()).unwrap();
                    let b = all.resolve(b.to_string()).unwrap();
                    let resolved = a - ((a - b) / Vec2::splat(2));
                    self.resolved = Some(resolved.clone());
                    resolved
                }
            }
        }
    }
}

trait ResolveFromMap<K, V> {
    fn resolve(&mut self, key: K) -> Option<Vec2>;
}

impl ResolveFromMap<String, Instruction> for HashMap<String, Instruction> {
    fn resolve(&mut self, key: String) -> Option<Vec2> {
        let mut val = self.remove(&key)?;
        let resolved = val.resolve(self);
        self.insert(key, val);
        Some(resolved)
    }
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-07.txt").trim();
        b.iter(move || assert_eq!(part_one(input), "14260,19169".to_string()));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-07.txt").trim();
        b.iter(move || assert_eq!(part_two(input), "14150,13947".to_string()));
    }
}

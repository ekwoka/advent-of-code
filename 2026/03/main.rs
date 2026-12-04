//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

use wasm_bindgen::prelude::*;
// use regex::regex;
// use web_sys::console;
// use std::collections::HashMap;
// use std::collections::HashSet;
// use std::collections::VecDeque;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> usize {
    let rows = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let min = 1;
    let max = rows.len().min(rows[0].len());
    let mut squares = 0;
    for size in min..=max {
        for y in 0..(rows.len() - size) {
            for x in 0..(rows[0].len() - size) {
                if rows[y][x] == '.' {
                    continue;
                }
                if rows[y][x + size] == '.' {
                    continue;
                }
                if rows[y + size][x] == '.' {
                    continue;
                }
                if rows[y + size][x + size] == '.' {
                    continue;
                }
                squares += 1;
            }
        }
    }
    squares
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> usize {
    let rows = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let min = 1;
    let max = rows.len().min(rows[0].len()) - 1;
    let mut squares = 0;
    for size in min..=max {
        for y in 0..(rows.len() - size) {
            for x in 0..(rows[0].len() - 1) {
                for hor in (1.max(size.saturating_sub(x)))..=(size.min(rows[0].len() - x - 1)) {
                    if rows[y][x] == '.' {
                        continue;
                    }
                    if rows[y + size - hor][x + hor] == '.' {
                        continue;
                    }
                    if rows[y + hor][x - (size - hor)] == '.' {
                        continue;
                    }
                    if rows[y + size][x + hor - (size - hor)] == '.' {
                        continue;
                    }
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-03.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 347));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-03.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 1_579));
    }
}

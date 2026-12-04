//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> usize {
    let id_counts: HashMap<String, usize> =
        input.split('\n').fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id.to_string()).or_default() += 1;
            acc
        });
    let mut ids = id_counts.into_iter().collect::<Vec<_>>();
    ids.sort_unstable_by(|a, b| b.1.cmp(&a.1));
    ids.into_iter()
        .take(3)
        .filter_map(|(id, _)| id.parse::<usize>().ok())
        .product()
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> usize {
    let id_counts: HashMap<String, usize> =
        input.split('\n').fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id.to_string()).or_default() += 1;
            acc
        });
    let mut ids = id_counts.into_iter().collect::<Vec<_>>();
    ids.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    ids.into_iter()
        .take(3)
        .filter_map(|(id, _)| id.parse::<usize>().ok())
        .product()
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-01.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 609_261_609));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-01.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 136_550_880));
    }
}

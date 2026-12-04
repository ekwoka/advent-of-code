//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> usize {
    let order = "roygbv";
    let mut movement = 0;
    let mut current = 0;
    for ch in input.chars() {
        let target = order.find(ch).unwrap_or_default();
        movement += ((target + order.len() - 1 - current) % order.len()) + 1;
        current = target;
    }
    movement
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> usize {
    let order = "roygbv";
    let mut char_counts: [usize; 6] =
        input
            .chars()
            .filter_map(|wp| order.find(wp))
            .fold([0; 6], |mut acc, idx| {
                acc[idx] += 1;
                acc
            });
    let mut movement = 0;
    let mut current = 0;
    while char_counts.iter().sum::<usize>() > 0 {
        for pos in (0..=current).rev().chain((current + 1..order.len()).rev()) {
            if char_counts[pos] > 0 {
                let distance = ((pos + order.len() - 1 - current) % order.len()) + 1;
                char_counts[pos] -= 1;
                movement += distance;
                current = pos;
                break;
            }
        }
    }
    movement
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-02.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 3_411));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-02.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 5_623));
    }
}

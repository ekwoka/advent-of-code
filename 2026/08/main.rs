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
pub fn part_one(input: &str) -> String {
    let parts = input.lines().collect::<Vec<_>>();
    let (_, seed) = parts[0].split_once(' ').unwrap();
    let start = parts[1]
        .split(' ')
        .last()
        .and_then(|start| start.parse::<usize>().ok())
        .unwrap();
    let length = parts[2]
        .split(' ')
        .last()
        .and_then(|start| start.parse::<usize>().ok())
        .unwrap();
    let mut pass = seed.chars().collect::<Vec<_>>();
    let mut step = 1;
    while pass.len() < start + length {
        for n in (step - 1..step - 1 + step).rev() {
            pass.push(pass[n]);
        }
        step += 1;
    }
    pass.into_iter().skip(start - 1).take(length).collect()
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> String {
    let parts = input.lines().collect::<Vec<_>>();
    let (_, seed) = parts[0].split_once(' ').unwrap();
    let seed = seed.chars().collect::<Vec<_>>();
    let start = parts[1]
        .split(' ')
        .last()
        .and_then(|start| start.parse::<u64>().ok())
        .unwrap()
        + 100_000_000_000_000;
    let length = parts[2]
        .split(' ')
        .last()
        .and_then(|start| start.parse::<u64>().ok())
        .unwrap();
    let mut indexes = (0..length).map(|i| start + i - 1).collect::<Vec<_>>();
    while indexes.iter().any(|i| *i >= seed.len() as u64) {
        for idx in &mut indexes {
            if *idx < seed.len() as u64 {
                continue;
            }
            let ref_idx = *idx - seed.len() as u64;
            let step = ((8 * ref_idx + 1).isqrt() + 1) / 2;
            let offset = ref_idx - ((step - 1) * step / 2);
            *idx = (step - 1) * 2 - offset;
        }
    }
    indexes.into_iter().map(|i| seed[i as usize]).collect()
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-08.txt").trim();
        b.iter(move || assert_eq!(part_one(input), "stbgfjqgvstqfjvs".to_string()));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-08.txt").trim();
        b.iter(move || assert_eq!(part_two(input), "gfjvvgqtbjvstbgf".to_string()));
    }
}

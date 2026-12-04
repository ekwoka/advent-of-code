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
    input
        .lines()
        .map(|line| {
            let line = line.bytes().collect::<Vec<_>>();
            'size: for p in 1..line.len() {
                let mut pattern = vec![b'?'; p];
                for (i, &c) in line.iter().enumerate() {
                    if c == b'?' {
                        continue;
                    }
                    let slot = &mut pattern[i % p];
                    if *slot == b'?' {
                        *slot = c;
                    } else if *slot != c {
                        continue 'size;
                    }
                }
                return p;
            }
            line.len()
        })
        .sum::<usize>()
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> usize {
    let code = input
        .lines()
        .flat_map(|line| line.bytes())
        .collect::<Vec<_>>();

    'size: for p in 1..code.len() {
        let mut pattern = vec![b'?'; p];
        for (i, &c) in code.iter().enumerate() {
            if c == b'?' {
                continue;
            }
            let slot = &mut pattern[i % p];
            if *slot == b'?' {
                *slot = c;
            } else if *slot != c {
                continue 'size;
            }
        }
        return p;
    }
    code.len()
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-04.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 7_934));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-04.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 1_684));
    }
}

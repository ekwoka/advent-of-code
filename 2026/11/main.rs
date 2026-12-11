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
    let mut acc = 2026i64;
    for instruction in input.lines().filter_map(|line| line.strip_prefix("acc = ")) {
        if let Some((op, cond)) = instruction.split_once(" if ") {
            let compare = cond.split(' ').last().unwrap().parse::<i64>().unwrap();
            if cond.contains('>') && acc <= compare {
                continue;
            }
            if cond.contains('<') && acc >= compare {
                continue;
            }
            if op.contains('+') {
                let add = op.split(' ').last().unwrap().parse::<i64>().unwrap();
                acc += add;
            } else {
                let base = op.split(' ').nth(0).unwrap().parse::<i64>().unwrap();
                acc = base - acc;
            }
        } else {
            if instruction.contains('+') {
                let add = instruction
                    .split(' ')
                    .last()
                    .unwrap()
                    .parse::<i64>()
                    .unwrap();
                acc += add;
            } else {
                let base = instruction
                    .split(' ')
                    .nth(0)
                    .unwrap()
                    .parse::<i64>()
                    .unwrap();
                acc = base - acc;
            }
        }
    }
    acc as usize
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> u64 {
    let mut ranges = vec![(2026i64, 2027i64)];
    for instruction in input
        .lines()
        .rev()
        .filter_map(|line| line.strip_prefix("acc = "))
    {
        let mut new_ranges: Vec<(i64, i64)> = ranges
            .into_iter()
            .flat_map(|(a, b)| {
                let op = instruction
                    .split_once(" if ")
                    .map(|(i, _)| i)
                    .unwrap_or(instruction);
                let mut new_range = if op.contains('+') {
                    let add = op.split(' ').last().unwrap().parse::<i64>().unwrap();
                    (a - add, b - add)
                } else {
                    let base = op.split(' ').nth(0).unwrap().parse::<i64>().unwrap();
                    (base - a, base - b)
                };
                if new_range.1 < new_range.0 {
                    new_range = (new_range.1 + 1, new_range.0 + 1);
                }
                if let Some((_, cond)) = instruction.split_once(" if ") {
                    let mut accs = vec![];
                    let compare = cond.split(' ').last().unwrap().parse::<i64>().unwrap();
                    if cond.contains('>') {
                        if b - 1 <= compare {
                            accs.push((a, b));
                        } else if a <= compare {
                            accs.push((a, compare + 1));
                        }

                        if new_range.0 > compare {
                            accs.push(new_range);
                        } else if new_range.1 - 1 > compare {
                            accs.push((compare + 1, new_range.1));
                        }
                    }
                    if cond.contains('<') {
                        if a >= compare {
                            accs.push((a, b));
                        } else if b > compare {
                            accs.push((compare, b));
                        }

                        if new_range.1 - 1 < compare {
                            accs.push(new_range);
                        } else if new_range.0 < compare {
                            accs.push((new_range.0, compare));
                        }
                    }
                    return accs;
                } else {
                    return vec![new_range];
                }
            })
            .collect();
        new_ranges.sort_unstable_by_key(|r| r.0);

        ranges = new_ranges
            .chunk_by(|a, b| a.1 == b.0)
            .map(|c| (c[0].0, c[c.len() - 1].1))
            .collect();
    }
    ranges.into_iter().map(|(a, b)| b - a).sum::<i64>() as u64
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-11.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 20_000_939));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-11.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 181_611_556_387_898));
    }
}

//! ```cargo
//! [dependencies]
//! itertools.version = "0.15.0"
//! ```
#![feature(test)]

use itertools::Itertools;
use std::collections::HashSet;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> usize {
    let buttons = input
        .split(' ')
        .map(|button| Button::from(button))
        .collect::<Vec<_>>();
    let singles = buttons.iter().cloned().permutations(1);
    let doubles = std::iter::repeat_n(buttons.iter().cloned(), 2).multi_cartesian_product();
    let triples = std::iter::repeat_n(buttons.iter().cloned(), 3).multi_cartesian_product();
    singles
        .chain(doubles)
        .chain(triples)
        .map(|combo| {
            let mut display = "0".to_string();
            for press in combo {
                display = press.apply(display);
            }
            display.parse::<usize>().unwrap()
        })
        .unique()
        .sum()
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> usize {
    let buttons = input
        .split(' ')
        .map(|button| Button::from(button))
        .collect::<Vec<_>>();
    let mut unique_values = HashSet::<usize>::new();
    let mut stack = vec!["0".to_string()];
    while let Some(display) = stack.pop() {
        unique_values.insert(display.parse::<usize>().unwrap());
        for button in buttons.iter() {
            let next = button.apply(display.clone());
            if !unique_values.contains(&next.parse::<usize>().unwrap())
                && next.parse::<usize>().unwrap() < 10000
            {
                stack.push(next);
            }
        }
    }

    unique_values.into_iter().sum()
}

#[derive(Clone, Debug)]
enum Button {
    Backspace,
    Octal,
    Append(char),
    Divide(usize),
    Multiply(usize),
    Convert(char, char),
}

impl From<&str> for Button {
    fn from(input: &str) -> Self {
        if input == "[bksp]" {
            return Self::Backspace;
        }
        if input == "[oct]" {
            return Self::Octal;
        }
        if input.starts_with("[*") {
            let factor = input
                .chars()
                .nth(2)
                .unwrap()
                .to_string()
                .parse::<usize>()
                .unwrap();
            return Self::Multiply(factor);
        }
        if input.starts_with("[/") {
            let divisor = input
                .chars()
                .nth(2)
                .unwrap()
                .to_string()
                .parse::<usize>()
                .unwrap();
            return Self::Divide(divisor);
        }
        if input.contains("->") {
            let from = input.chars().nth(1).unwrap();
            let to = input.chars().nth(4).unwrap();
            return Self::Convert(from, to);
        }
        let to_append = input.chars().nth(1).unwrap();
        return Self::Append(to_append);
    }
}

impl Button {
    fn apply(&self, rhs: String) -> String {
        use Button::*;
        match self {
            Backspace => {
                if rhs.len() == 1 {
                    "0".to_string()
                } else {
                    let mut trimmed = rhs.clone();
                    trimmed.pop();
                    trimmed
                }
            }
            Octal => {
                let value = rhs.parse::<usize>().unwrap();
                format!("{value:o}")
            }
            Append(ch) => {
                let mut expanded = rhs.clone();
                expanded.push(*ch);
                expanded
            }
            Divide(divisor) => {
                let value = rhs.parse::<usize>().unwrap() / divisor;
                format!("{value}")
            }
            Multiply(factor) => {
                let value = rhs.parse::<usize>().unwrap() * factor;
                format!("{value}")
            }
            Convert(a, b) => rhs
                .chars()
                .map(|ch| if &ch == a { *b } else { ch })
                .collect(),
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
        let input = include_str!("../../node_modules/.aoc-cache/2026-05.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 17_816));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-05.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 39_998_223));
    }
}

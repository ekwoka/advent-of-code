//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::collections::BinaryHeap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> u64 {
    input
        .split("\n\n")
        .map(|area| {
            (
                area.lines().count(),
                area.lines()
                    .nth(0)
                    .map(|line| line.len())
                    .unwrap_or_default(),
                area.lines()
                    .flat_map(|line| line.chars().map(|ch| ch as u8))
                    .collect::<Vec<_>>(),
            )
        })
        .map(|(height, width, grid)| solve_area(grid.as_slice(), width, height) as u64)
        .product()
}

fn solve_area(grid: &[u8], width: usize, height: usize) -> usize {
    let mut chunk_offsets = find_chunks(grid, width);
    chunk_offsets.push(width);
    chunk_offsets
        .array_windows::<2>()
        .map(|[start, end]| {
            let local_width = end - start + 1;
            solve_chunk(grid, start - 1, local_width, height, width)
        })
        .sum()
}

fn find_chunks(grid: &[u8], width: usize) -> Vec<usize> {
    grid.iter()
        .skip(width)
        .take(width)
        .enumerate()
        .filter_map(|(i, c)| if c == &b'@' { Some(i) } else { None })
        .collect()
}

fn solve_chunk(
    grid: &[u8],
    offset: usize,
    width: usize,
    height: usize,
    full_width: usize,
) -> usize {
    let start = offset + full_width + 1;
    let start_position = (start % full_width - offset, start / full_width);
    let target = (height - 2) * full_width + width - 2 + offset;
    let target_position = (width - 2, height - 2);
    assert!(start_position == (1, 1));
    assert!(grid[start] == b'@');
    assert!(grid[target] == b'S');
    let mut queue = BinaryHeap::<(Reverse<usize>, usize, (usize, usize))>::new();
    queue.push((
        Reverse(start_position.distance(&target_position)),
        0,
        start_position,
    ));
    let mut visited = BTreeSet::new();
    while let Some((Reverse(cost), steps, position)) = queue.pop() {
        let linear_pos = position.0 + offset + (position.1 * full_width);
        if grid[linear_pos] == b'#' {
            continue;
        }
        if position == target_position {
            assert!(grid[linear_pos] == b'S');
            return cost;
        }
        visited.insert(position);
        position.neighbors().into_iter().for_each(|pos| {
            if !visited.contains(&pos) && pos.0 > 0 && pos.1 > 0 && pos.1 < height && pos.0 < width
            {
                queue.push((
                    Reverse(steps + 1 + pos.distance(&target_position)),
                    steps + 1,
                    pos,
                ));
            }
        });
    }
    0
}

trait Vec2Like {
    fn distance(&self, rhs: &Self) -> usize;
    fn neighbors(&self) -> [Self; 4]
    where
        Self: Sized;
    fn in_dir(&self, dir: u8) -> Self;
}

impl Vec2Like for (usize, usize) {
    fn distance(&self, rhs: &Self) -> usize {
        self.0.abs_diff(rhs.0) + self.1.abs_diff(rhs.1)
    }
    fn neighbors(&self) -> [Self; 4] {
        [
            (self.0 - 1, self.1),
            (self.0 + 1, self.1),
            (self.0, self.1 - 1),
            (self.0, self.1 + 1),
        ]
    }
    fn in_dir(&self, dir: u8) -> Self {
        match dir {
            0 => (self.0 - 1, self.1),
            1 => (self.0 + 1, self.1),
            2 => (self.0, self.1 - 1),
            3 => (self.0, self.1 + 1),
            _ => unreachable!(),
        }
    }
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> u64 {
    input
        .split("\n\n")
        .map(|area| {
            (
                area.lines().count(),
                area.lines()
                    .nth(0)
                    .map(|line| line.len())
                    .unwrap_or_default(),
                area.lines()
                    .flat_map(|line| line.chars().map(|ch| ch as u8))
                    .collect::<Vec<_>>(),
            )
        })
        .map(|(height, width, grid)| solve_area_broadcast(grid.as_slice(), width, height) as u64)
        .product()
}

fn solve_area_broadcast(grid: &[u8], width: usize, height: usize) -> usize {
    let starting_bots = find_chunks(grid, width)
        .into_iter()
        .map(|x| (x, 1))
        .collect::<Vec<_>>();
    let target_shelters = find_shelters(grid, width, height)
        .into_iter()
        .map(|x| (x, height - 2))
        .collect::<Vec<_>>();
    let distances = fill_grid_bfs(grid, width, height);
    let mut queue = BinaryHeap::<(Reverse<(usize, usize)>, usize, Vec<(usize, usize)>)>::new();
    queue.push((
        Reverse((
            get_area_distances(&distances, width, &starting_bots, false),
            get_area_distances(&distances, width, &starting_bots, true),
        )),
        0,
        starting_bots,
    ));
    let mut visited = BTreeSet::<Vec<(usize, usize)>>::new();
    while let Some((Reverse(_), steps, positions)) = queue.pop() {
        if positions
            .iter()
            .zip(target_shelters.iter())
            .all(|(position, target)| position == target)
        {
            return steps;
        }
        visited.insert(positions.clone());
        (0..=3).for_each(|dir| {
            let new_positions = positions
                .iter()
                .cloned()
                .map(|pos| {
                    let new_pos = pos.in_dir(dir);
                    let new_linear = new_pos.0 + (new_pos.1 * width);
                    if grid[new_linear] == b'#' {
                        pos
                    } else {
                        new_pos
                    }
                })
                .collect::<Vec<_>>();
            if !visited.contains(&new_positions) {
                queue.push((
                    Reverse((
                        steps
                            + 1usize
                            + get_area_distances(&distances, width, &new_positions, false),
                        get_area_distances(&distances, width, &new_positions, true),
                    )),
                    steps + 1,
                    new_positions,
                ));
            }
        });
    }
    0
}

fn find_shelters(grid: &[u8], width: usize, height: usize) -> Vec<usize> {
    grid.iter()
        .skip(width * (height - 2))
        .take(width)
        .enumerate()
        .filter_map(|(i, c)| if c == &b'S' { Some(i) } else { None })
        .collect()
}

fn get_area_distances(
    distances: &[usize],
    width: usize,
    check_positions: &Vec<(usize, usize)>,
    sum: bool,
) -> usize {
    let distances = check_positions.iter().map(|pos| {
        let linear_pos = pos.0 + (pos.1 * width);
        distances[linear_pos]
    });
    if sum {
        distances.sum()
    } else {
        distances.max().unwrap_or_default()
    }
}

fn fill_grid_bfs(grid: &[u8], width: usize, height: usize) -> Vec<usize> {
    let mut distances = vec![0; grid.len()];
    let mut chunk_offsets = find_chunks(grid, width);
    chunk_offsets.push(width);
    for [start, end] in chunk_offsets.array_windows::<2>() {
        let local_width = end - start + 1;
        fill_chunk_bfs(grid, start - 1, local_width, height, width, &mut distances);
    }
    distances
}

fn fill_chunk_bfs(
    grid: &[u8],
    offset: usize,
    width: usize,
    height: usize,
    full_width: usize,
    distances: &mut [usize],
) {
    let start_position = (width - 2, height - 2);
    let mut queue = Vec::<(usize, (usize, usize))>::new();
    queue.push((0, start_position.clone()));
    let mut visited = BTreeSet::new();
    while let Some((steps, position)) = queue.pop() {
        let linear_pos = position.0 + offset + (position.1 * full_width);
        if grid[linear_pos] == b'#' {
            continue;
        }
        distances[linear_pos] = steps;
        visited.insert(position);
        position.neighbors().into_iter().for_each(|pos| {
            if !visited.contains(&pos) && pos.0 > 0 && pos.1 > 0 && pos.1 < height && pos.0 < width
            {
                queue.push((steps + 1, pos));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use test::Bencher;
    #[bench]
    fn part_one_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-10.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 34_741_923_840));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-10.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 801_472_512));
    }
}

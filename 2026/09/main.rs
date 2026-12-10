//! ```cargo
//! [dependencies]
//! ```
#![feature(test)]

#[path = "../../utils/main.rs"]
mod utils;

use std::cell::RefCell;
use utils::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}
#[wasm_bindgen]
pub fn part_one(input: &str) -> u64 {
    let grid = input
        .lines()
        .map(|line| line.chars().map(Trace::from).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let grid = collapse(grid).expect("Should only fill solvable spaces");
    grid.into_iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.into_iter().enumerate().map(move |(x, trace)| {
                trace.time() as u64 * (1 as u64 + y as u64 + x as u64 * 1000)
            })
        })
        .sum()
}

#[wasm_bindgen]
pub fn part_two(input: &str) -> u64 {
    let grid = input
        .lines()
        .map(|line| line.chars().map(Trace::from).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let obstructions = grid
        .iter()
        .flat_map(|row| row.iter())
        .filter(|trace| *trace == &Trace::Obstruction)
        .count();
    let mut visited = vec![false; grid.len() * grid[0].len()];
    visited[0] = true;
    let grid =
        step(grid, visited, Vec2::ZERO, Vec2::X, 1 + obstructions).expect("An Answer To Be Found");
    grid.into_iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.into_iter().enumerate().map(move |(x, trace)| {
                trace.time() as u64 * (1 as u64 + y as u64 + x as u64 * 1000)
            })
        })
        .sum()
}

fn step(
    grid: Vec<Vec<Trace>>,
    mut visited: Vec<bool>,
    mut location: Vec2,
    mut next: Vec2,
    mut steps: usize,
) -> Option<Vec<Vec<Trace>>> {
    let height = grid.len();
    let width = grid[0].len();
    let grid = collapse(grid)?;
    loop {
        if steps == height * width {
            return Some(grid);
        };
        if next == Vec2::ZERO {
            return None;
        }
        if grid[next.y as usize][next.x as usize] == Trace::Damaged {
            break;
        }
        let future = connections_from(next - location)
            .into_iter()
            .map(|(trace, dir)| (trace, next + dir))
            .filter(|(_, dir)| {
                dir.y < height as i32 && dir.y >= 0 && dir.x < width as i32 && dir.x >= 0
            })
            .filter(|(trace, _)| &grid[next.y as usize][next.x as usize] == trace)
            .nth(0)
            .map(|(_, pos)| pos);
        match future {
            Some(future) => {
                visited[next.y as usize * width + next.x as usize] = true;
                location = next;
                next = future;
                steps += 1;
            }
            None => {
                break;
            }
        }
    }
    let current = grid[next.y as usize][next.x as usize].clone();
    connections_from(next - location)
        .into_iter()
        .map(|(trace, dir)| (trace, next + dir))
        .filter(|(_, dir)| {
            dir.y < height as i32 && dir.y >= 0 && dir.x < width as i32 && dir.x >= 0
        })
        .filter(|(trace, _)| current == Trace::Damaged || &current == trace)
        .filter_map(|(trace, dir)| {
            let mut grid = grid.clone();
            grid[next.y as usize][next.x as usize] = trace;
            let mut visited = visited.clone();
            visited[next.y as usize * width + next.x as usize] = true;
            if !fill_reaches_all(&grid, &visited, dir) {
                return None;
            }
            step(grid, visited, next, dir, steps + 1)
        })
        .nth(0)
}

/// Checks that a single path can still start at `start`, cover every unvisited,
/// non-obstruction cell exactly once, and finish at the origin.
///
/// Iterative DFS from `start` that records discovery order and low-links. When a
/// child subtree only connects back through its parent (a "one-door" region), it
/// must contain the origin, and neither the start nor the origin may split the region.
fn fill_reaches_all(grid: &[Vec<Trace>], visited: &[bool], start: Vec2) -> bool {
    let width = grid[0].len();
    let height = grid.len();
    let (x, y) = (start.x as usize, start.y as usize);
    let s = y * width + x;
    let t = 0; // The origin: already visited, but it's where the path must end.
    if visited[s] || grid[y][x] == Trace::Obstruction {
        return true; // Not an open cell; the walk will validate it.
    }
    let open =
        |i: usize| (!visited[i] || i == t) && grid[i / width][i % width] != Trace::Obstruction;

    let mut order = vec![0u32; width * height]; // 0 = not yet reached
    let mut low = vec![0u32; width * height];
    let mut has_t = vec![false; width * height];
    let mut counter = 1;
    order[s] = 1;
    low[s] = 1;
    has_t[s] = s == t;
    let mut root_children = 0;
    // (cell, parent, next direction to try)
    let mut stack = vec![(s, usize::MAX, 0u8)];
    while let Some(&mut (v, parent, ref mut d)) = stack.last_mut() {
        if *d < 4 {
            let (vx, vy) = (v % width, v / width);
            let dir = *d;
            let n = match dir {
                0 if vx > 0 => Some(v - 1),
                1 if vx + 1 < width => Some(v + 1),
                2 if vy > 0 => Some(v - width),
                3 if vy + 1 < height => Some(v + width),
                _ => None,
            };
            *d += 1;
            // Only follow an edge both cells' traces allow (`dir ^ 1` is the opposite side).
            let Some(n) = n.filter(|&n| {
                open(n)
                    && allows(&grid[vy][vx], dir)
                    && allows(&grid[n / width][n % width], dir ^ 1)
            }) else {
                continue;
            };
            if order[n] == 0 {
                counter += 1;
                order[n] = counter;
                low[n] = counter;
                has_t[n] = n == t;
                stack.push((n, v, 0));
            } else if n != parent {
                low[v] = low[v].min(order[n]);
            }
        } else {
            stack.pop();
            if parent == usize::MAX {
                continue;
            }
            low[parent] = low[parent].min(low[v]);
            has_t[parent] |= has_t[v];
            if low[v] >= order[parent] {
                // `v`'s subtree hangs off `parent` alone.
                if parent == s {
                    root_children += 1;
                    if root_children > 1 {
                        return false; // Removing the start splits the region.
                    }
                } else if parent == t || !has_t[v] {
                    return false; // Origin splits the region, or a pocket without the origin.
                }
            }
        }
    }
    // Every open cell must have been reached.
    (0..width * height).all(|i| !open(i) || order[i] != 0)
}

/// Whether a cell holding `trace` can connect out of side `dir`
/// (0 = west, 1 = east, 2 = north, 3 = south). Unresolved cells can go any way.
fn allows(trace: &Trace, dir: u8) -> bool {
    use Trace::*;
    match trace {
        Damaged => true,
        Obstruction => false,
        Horizontal => dir <= 1,
        Vertical => dir >= 2,
        BottomRight => dir == 1 || dir == 3,
        BottomLeft => dir == 0 || dir == 3,
        TopRight => dir == 1 || dir == 2,
        TopLeft => dir == 0 || dir == 2,
    }
}

fn collapse(mut grid: Vec<Vec<Trace>>) -> Option<Vec<Vec<Trace>>> {
    let height = grid.len();
    let width = grid[0].len();
    thread_local! {
      static QUEUE: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
    }
    QUEUE.with_borrow_mut(|queue| {
        queue.clear();
        queue.extend((0..height).flat_map(|y| (0..width).map(move |x| (x, y.clone()))));
        while let Some((x, y)) = queue.pop() {
            use Trace::*;
            if grid[y][x] == Damaged {
                let mut connections = (0, 0, 0, 0);
                if let Some(north) =
                    (if y > 0 { grid.get(y - 1) } else { None }).and_then(|row| row.get(x))
                {
                    match north {
                        Obstruction | TopRight | TopLeft | Horizontal => connections.0 = -1,
                        Vertical | BottomRight | BottomLeft => connections.0 = 1,
                        _ => {}
                    }
                } else {
                    connections.0 = -1;
                }
                if let Some(east) = grid.get(y).and_then(|row| row.get(x + 1)) {
                    match east {
                        Obstruction | TopRight | BottomRight | Vertical => connections.1 = -1,
                        Horizontal | TopLeft | BottomLeft => connections.1 = 1,
                        _ => {}
                    }
                } else {
                    connections.1 = -1;
                }
                if let Some(south) = grid.get(y + 1).and_then(|row| row.get(x)) {
                    match south {
                        Obstruction | BottomRight | BottomLeft | Horizontal => connections.2 = -1,
                        Vertical | TopRight | TopLeft => connections.2 = 1,
                        _ => {}
                    }
                } else {
                    connections.2 = -1;
                }
                if let Some(west) = grid
                    .get(y)
                    .and_then(|row| if x > 0 { row.get(x - 1) } else { None })
                {
                    match west {
                        Obstruction | TopLeft | BottomLeft | Vertical => connections.3 = -1,
                        Horizontal | TopRight | BottomRight => connections.3 = 1,
                        _ => {}
                    }
                } else {
                    connections.3 = -1;
                }
                let new = match connections {
                    (-1, -1, -1, _) | (-1, -1, _, -1) | (-1, _, -1, -1) | (_, -1, -1, -1) => {
                        return None;
                    }
                    (1, 1, 1, _) | (1, 1, _, 1) | (1, _, 1, 1) | (_, 1, 1, 1) => {
                        return None;
                    }
                    (1, _, 1, _) | (_, -1, _, -1) => Vertical,
                    (_, 1, _, 1) | (-1, _, -1, _) => Horizontal,
                    (_, 1, 1, _) | (-1, _, _, -1) => BottomRight,
                    (_, _, 1, 1) | (-1, -1, _, _) => BottomLeft,
                    (1, _, _, 1) | (_, -1, -1, _) => TopLeft,
                    (1, 1, _, _) | (_, _, -1, -1) => TopRight,
                    _ => Damaged,
                };
                if new != Damaged {
                    grid[y][x] = new;
                    if y > 0 {
                        queue.push((x, y - 1));
                    }
                    if x > 0 {
                        queue.push((x - 1, y));
                    }
                    if y < height - 1 {
                        queue.push((x, y + 1));
                    }
                    if x < width - 1 {
                        queue.push((x + 1, y));
                    }
                }
            }
        }
        Some(grid)
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

impl Trace {
    fn time(&self) -> i32 {
        use Trace::*;
        match self {
            Vertical => 2,
            Horizontal => 3,
            BottomRight => 5,
            BottomLeft => 7,
            TopRight => 11,
            TopLeft => 13,
            _ => 0,
        }
    }
}

fn connections_from(input: Vec2) -> Vec<(Trace, Vec2)> {
    use Trace::*;
    match input {
        Vec2::NEG_Y => vec![
            (BottomLeft, Vec2::NEG_X),
            (BottomRight, Vec2::X),
            (Vertical, Vec2::NEG_Y),
        ],
        Vec2::X => vec![
            (TopLeft, Vec2::NEG_Y),
            (Horizontal, Vec2::X),
            (BottomLeft, Vec2::Y),
        ],
        Vec2::Y => vec![
            (TopRight, Vec2::X),
            (Vertical, Vec2::Y),
            (TopLeft, Vec2::NEG_X),
        ],
        Vec2::NEG_X => vec![
            (BottomRight, Vec2::Y),
            (Horizontal, Vec2::NEG_X),
            (TopRight, Vec2::NEG_Y),
        ],
        _ => vec![],
    }
}

impl From<char> for Trace {
    fn from(ch: char) -> Trace {
        use Trace::*;
        match ch {
            '#' => Obstruction,
            '.' => Damaged,
            '|' => Vertical,
            '-' => Horizontal,
            'F' => BottomRight,
            '7' => BottomLeft,
            'L' => TopRight,
            'J' => TopLeft,
            _ => unreachable!(),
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
        let input = include_str!("../../node_modules/.aoc-cache/2026-09.txt").trim();
        b.iter(move || assert_eq!(part_one(input), 7_900_614_718));
    }
    #[bench]
    fn part_two_bench(b: &mut Bencher) {
        let input = include_str!("../../node_modules/.aoc-cache/2026-09.txt").trim();
        b.iter(move || assert_eq!(part_two(input), 8_724_107_804));
    }
}

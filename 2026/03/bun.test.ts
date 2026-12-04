import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 3);

const sample = `.##..
.##.#
.....
#.##.
..##.`;
describe('2026 Day 3 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe(2);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(347);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(`#...#
.....
.....
.....
#...#`)).toBe(1);
    expect(part_two(`.#...
....#
.....
#....
...#.`)).toBe(1);
    expect(part_two(`....#..
.......
#......
.......
......#
.......
..#....`)).toBe(1);
    expect(part_two(`..#....
....#..
.#....#
...#...
#....#.
..#....
....#..`)).toBe(6);
    expect(part_two(`#.###
.##.#
##.##
.#.#.
.##.#`)).toBe(5);
    expect(part_two(`#######
#######
#######
#######
#######
#######
#######`)).toBe(196);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(1_579);
  }, 15_000);
});

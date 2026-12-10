import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 9);

const sampleone = `...#..
......
F...F.
L..7..
......
...#..`
const sampletwo = `..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........`;
describe('2026 Day 9 Rust', async () => {
  const { part_one, part_two, solve } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sampleone)).toBe(290_521n);
    expect(part_one(sampletwo)).toBe(1_853_455n);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(7_900_614_718n);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(sampleone)).toBe(662_985n);
    expect(part_two(sampletwo)).toBe(2_663_193n);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(8_724_107_804n);
  }, 15_000);
});

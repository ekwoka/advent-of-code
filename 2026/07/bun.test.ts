import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 7);

const sample = `A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B`;
describe('2026 Day 7 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe("10185,13797");
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe("14260,19169");
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe("14150,13947");
  }, 15_000);
});

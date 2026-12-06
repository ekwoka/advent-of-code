import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 6);

const sample = `7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3`;
describe('2026 Day 6 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe(6);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(246);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe("46,38");
  }, 15_000);
});

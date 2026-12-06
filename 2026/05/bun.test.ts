import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 5);

const sample = `[9] [*9] [/2] [1->9] [oct] [bksp]`;
describe('2026 Day 5 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe(4_268);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(17_816);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(sample)).toBe(35_332_647);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(39_998_223);
  }, 15_000);
});

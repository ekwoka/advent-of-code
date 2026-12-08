import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 8);

const sample = `Seed: abcde
Password start: 60
Password length: 8`;
describe('2026 Day 8 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe("dceacbed");
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe("stbgfjqgvstqfjvs");
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(sample)).toBe("edebcaac");
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe("gfjvvgqtbjvstbgf");
  }, 15_000);
});

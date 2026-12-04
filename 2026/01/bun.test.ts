import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 1);

const sample = `57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76`;

describe('2026 Day 1 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe(186_276);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(609_261_609);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(sample)).toBe(193_050);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(136_550_880);
  }, 15_000);
});

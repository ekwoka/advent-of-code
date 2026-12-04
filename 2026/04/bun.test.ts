import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 4);

const sample = `rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???`;
const sample2 = `rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r`;
describe('2026 Day 4 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe(16);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(7_934);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(sample2)).toBe(16);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(1_684);
  }, 15_000);
});

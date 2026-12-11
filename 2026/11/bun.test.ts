import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 11);

const sample = `acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359`;
describe('2026 Day 11 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(sample)).toBe(3_545);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(20_000_939);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(sample)).toBe(40n);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(181_611_556_387_898n);
  }, 15_000);
});

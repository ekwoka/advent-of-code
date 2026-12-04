import { getInputRaw } from '../../utils';

const input = await getInputRaw(2026, 2);

describe('2026 Day 2 Rust', async () => {
  const { part_one, part_two } = await import('./main.rs');
  it('Passes Part 1 Test', () => {
    expect(part_one(`roygbv`)).toBe(11);
    expect(part_one(`vbgyor`)).toBe(30);
    expect(part_one(`vvvvvv`)).toBe(35);
  }, 15_000);
  it('Passes Part 1', () => {
    expect(part_one(input)).toBe(3_411);
  }, 15_000);
  it('Passes Part 2 Test', () => {
    expect(part_two(`rybryb`)).toBe(32);
    expect(part_two(`vrvbvg`)).toBe(33);
    expect(part_two(`groovyyoyo`)).toBe(55);
    expect(part_two(`roygbvroygbvroygbv`)).toBe(103);
  }, 15_000);
  it('Passes Part 2', () => {
    expect(part_two(input)).toBe(5_623);
  }, 15_000);
});

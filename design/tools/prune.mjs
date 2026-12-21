// Finite specialization oracle. Equivalence is scoped to the supplied values.
// Callers must enforce this domain or supply a checked fallback before use.
import assert from 'node:assert/strict';
import { decode, encode, run } from './um16.mjs';

export function analyze(code, values) {
  assert(Array.isArray(values) && values.length > 0, 'expected a nonempty array of k values');
  const domain = new Set();
  for (const k of values) {
    assert(Number.isInteger(k) && k >= 0 && k <= 65535, 'expected an unsigned 16-bit k');
    domain.add(k);
  }
  const original = encode(code);
  const source = decode(original);
  const live = new Set();
  const outcomes = source.map(() => new Set());
  for (const k of domain) {
    const trace = run(source, k);
    for (const pc of trace.path) live.add(pc);
    // Both outcomes can lead to the same PC. Count labels separately.
    for (const [pc, label] of trace.branches) outcomes[pc].add(label);
  }

  const pcMap = [], omitted = [], folded = [];
  for (let pc = 0; pc < source.length; pc++) {
    if (live.has(pc)) pcMap.push(pc);
    else omitted.push(pc);
  }
  const newIndex = new Map(pcMap.map((pc, index) => [pc, index]));
  function remap(target) {
    assert(newIndex.has(target), 'live edge to omitted instruction');
    return newIndex.get(target);
  }
  const residual = pcMap.map(pc => {
    const [op, a, b] = source[pc];
    if (op === 'jmp') return ['jmp', remap(a)];
    if (op !== 'br0') return source[pc];
    const labels = outcomes[pc];
    if (labels.size === 2) return ['br0', a, remap(b)];
    assert.equal(labels.size, 1, 'live decision without a witness');
    const zero = labels.has('zero');
    const target = zero ? b : pc + 1;
    folded.push({
      pc, kept: zero ? 'zero' : 'nonzero',
      removed: zero ? 'nonzero' : 'zero', target
    });
    // Even a fallthrough must consume one logical tick.
    return ['jmp', remap(target)];
  });

  const image = encode(residual);
  const decoded = decode(image);
  for (const k of domain) {
    const before = run(source, k), after = run(decoded, k);
    assert.deepEqual(after.result, before.result, 'changed result at k=' + k);
    assert.equal(after.ticks, before.ticks, 'changed ticks at k=' + k);
    assert.deepEqual(after.path.map(i => pcMap[i]), before.path, 'changed path at k=' + k);
    const branches = new Map(after.branches.map(([pc, label]) => [pcMap[pc], label]));
    for (const [pc, label] of before.branches) {
      if (outcomes[pc].size === 2) assert.equal(branches.get(pc), label);
      else assert(outcomes[pc].has(label));
    }
  }
  return {
    code: decoded, pcMap, omitted, folded,
    originalBytes: original.length, residualBytes: image.length, checked: domain.size
  };
}

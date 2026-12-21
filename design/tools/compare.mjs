// Trame paired benchmark arithmetic, Node 20+. This does not qualify a benchmark.
// Each pair compares the same work. A is frozen tuned assembly, B is the candidate.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';

const N = 40;
const names = ['elapsed_ns', 'joules', 'peak_bytes'];
const scope = 'Arithmetic only. Does not verify provenance, workload equivalence, independence, instrumentation or the declared family size.';

function requireValid(value, message) {
  if (!value) throw new Error(message);
}

function parseInput(text) {
  const data = JSON.parse(text);
  // JSON.parse accepts duplicate keys. Check the original valid JSON tokens too.
  const seen = [];
  for (const [token] of text.matchAll(/"(?:\\.|[^"\\])*"\s*:?|[{}]/g)) {
    if (token === '{') seen.push(new Set());
    else if (token === '}') seen.pop();
    else if (token.endsWith(':')) {
      const key = JSON.parse(token.slice(0, -1));
      requireValid(!seen.at(-1).has(key), 'duplicate JSON field: ' + key);
      seen.at(-1).add(key);
    }
  }
  return data;
}

function fields(obj, keys, label) {
  requireValid(obj !== null && typeof obj === 'object' && !Array.isArray(obj) &&
    Object.keys(obj).length === keys.length && keys.every(k => Object.hasOwn(obj, k)),
    label + ' must contain exactly ' + keys.join(', '));
}

function validatePair(pair, i) {
  const label = 'pairs[' + i + ']';
  fields(pair, ['order', 'a', 'b', 'ua', 'ub'], label);
  requireValid(pair.order === 'AB' || pair.order === 'BA', label + '.order must be AB or BA');
  for (const key of ['a', 'b', 'ua', 'ub']) {
    requireValid(Array.isArray(pair[key]) && pair[key].length === 3,
      label + '.' + key + ' must contain exactly three numbers');
  }
  for (const side of ['a', 'b']) {
    for (let j = 0; j < names.length; ++j) {
      const x = pair[side][j], u = pair['u' + side][j];
      requireValid(Number.isFinite(x) && x > 0, label + '.' + side + ': invalid ' + names[j]);
      if (j === 2) requireValid(Number.isSafeInteger(x), label + '.' + side + ': peak_bytes must be a safe integer');
      requireValid(Number.isFinite(u) && u >= 0 && u < x,
        label + '.u' + side + ': absolute uncertainty must be in [0, value) for ' + names[j]);
    }
  }
}

// Sum binomial coefficients exactly. With n = 40 every numerator fits binary64.
function upperTailNumerator(wins) {
  let term = 1n, sum = 0n;
  for (let k = 0; k <= N; ++k) {
    if (k >= wins) sum += term;
    term = term * BigInt(N - k) / BigInt(k + 1);
  }
  return sum;
}

export function compare(data) {
  fields(data, ['cell', 'familyCells', 'pairs'], 'input');
  const { cell, familyCells, pairs } = data;
  requireValid(typeof cell === 'string', 'cell must be a string');
  requireValid(Number.isSafeInteger(familyCells) && familyCells > 0, 'familyCells must be a positive safe integer');
  requireValid(Array.isArray(pairs) && pairs.length === N, 'exactly 40 pairs required');
  for (let i = 0; i < N; ++i) validatePair(pairs[i], i);
  requireValid(pairs.filter(p => p.order === 'AB').length === 20, 'exactly 20 AB and 20 BA pairs required');

  const metrics = {};
  const denominator = 1n << BigInt(N);
  const threshold = 0.05 / (3 * familyCells);
  for (const [j, name] of names.entries()) {
    let wins = 0;
    const ratios = pairs.map(({ a, b, ua, ub }, i) => {
      const ratio = b[j] / a[j];
      requireValid(Number.isFinite(ratio) && ratio > 0, 'pairs[' + i + ']: unrepresentable ratio for ' + name);
      if (b[j] + ub[j] < a[j] - ua[j]) ++wins;
      return ratio;
    }).sort((l, r) => l - r);
    const [lo, hi] = [ratios[19], ratios[20]];
    const median_ratio = lo + (hi - lo) / 2;
    const numerator = upperTailNumerator(wins);
    const p_value = Number(numerator) / Number(denominator);
    // Compare the exact tail with 1 / (60 * familyCells), without rounding.
    const pass = median_ratio < 1 && numerator * 60n * BigInt(familyCells) <= denominator;
    metrics[name] = { median_ratio, wins, p_value, threshold, pass };
  }
  const verdict = Object.values(metrics).every(m => m.pass) ? 'three_way_win' : 'not_demonstrated';
  return { cell, familyCells, pairs: N, metrics, verdict, scope };
}

function selfTest() {
  // Synthetic arithmetic fixtures only. These numbers describe no actual target.
  const sample = () => ({
    cell: 'synthetic', familyCells: 1,
    pairs: Array.from({ length: N }, (_, i) => ({
      order: i % 2 ? 'BA' : 'AB', a: [10, 4, 100], b: [5, 2, 50],
      ua: [0, 0, 0], ub: [0, 0, 0]
    }))
  });
  const win = compare(parseInput(JSON.stringify(sample())));
  assert.equal(win.verdict, 'three_way_win');
  for (const m of Object.values(win.metrics)) {
    assert.equal(m.median_ratio, 0.5);
    assert.equal(m.wins, N);
    assert.equal(m.p_value, 2 ** -40);
  }
  const tie = sample(), tradeoff = sample(), uncertain = sample(), uneven = sample();
  for (let i = 0; i < N; ++i) {
    tie.pairs[i].b = [...tie.pairs[i].a];
    tradeoff.pairs[i].b[2] = 110;
    uncertain.pairs[i].ua[0] = 3;
    uncertain.pairs[i].ub[0] = 2; // The two intervals touch.
    if (i >= 20) uneven.pairs[i].b[0] = 9;
  }
  assert.equal(compare(tie).verdict, 'not_demonstrated');
  assert.equal(compare(tie).metrics.joules.p_value, 1);
  assert.equal(compare(tradeoff).verdict, 'not_demonstrated');
  assert.equal(compare(tradeoff).metrics.elapsed_ns.pass, true);
  assert.equal(compare(uncertain).metrics.elapsed_ns.wins, 0);
  assert.equal(compare(uncertain).verdict, 'not_demonstrated');
  assert.equal(compare(uneven).metrics.elapsed_ns.median_ratio, 0.7);
  const adjustment = sample();
  for (const row of adjustment.pairs.slice(28)) row.b = [...row.a];
  assert.equal(compare(adjustment).verdict, 'three_way_win');
  adjustment.familyCells = 3;
  assert.equal(compare(adjustment).verdict, 'not_demonstrated');

  for (const damage of [
    d => d.pairs.pop(), d => d.pairs.push(d.pairs[0]), d => { d.familyCells = 0; },
    d => { d.pairs[1].order = 'AB'; }, d => { d.pairs[0].order = 'XX'; },
    d => { d.pairs[1].a[0] = 0; }, d => { d.pairs[0].a[2] = 2.5; },
    d => { d.pairs[1].b[0] = Infinity; }, d => { d.pairs[2].ua[0] = -1; },
    d => { d.pairs[0].ub[1] = 2; }, d => { d.pairs[0].a[0] = Number.MIN_VALUE; },
    d => { d.extra = 1; }, d => { delete d.pairs[3].b; }, d => d.pairs[0].ua.pop()
  ]) {
    const data = sample();
    damage(data);
    assert.throws(() => compare(data));
  }
  assert.throws(() => parseInput('{"cell":"first","cell":"second"}'), /duplicate/);
  console.log('PASS: synthetic arithmetic and rejection tests only. No benchmark was run.');
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    requireValid(process.argv.length === 3, 'Usage: node tools/compare.mjs --self-test | FILE.json');
    if (process.argv[2] === '--self-test') selfTest();
    else console.log(JSON.stringify(compare(parseInput(readFileSync(process.argv[2], 'utf8'))), null, 2));
  } catch (error) {
    console.error('Invalid comparison: ' + error.message);
    process.exitCode = 2;
  }
}

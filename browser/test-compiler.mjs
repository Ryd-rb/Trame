import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {decode} from '../design/tools/um16.mjs';
import {compile, parseProgram} from './compiler.mjs';

const read = path => readFileSync(new URL(path, import.meta.url));
const program = code => ({format:'um.program/1', profile:'UM16', code});
function instantiate(bytes) {
  const module = new WebAssembly.Module(bytes);
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  assert.deepEqual(WebAssembly.Module.exports(module), [{name:'run', kind:'function'}]);
  return new WebAssembly.Instance(module).exports.run;
}

const split = parseProgram(read('../design/examples/split/split.trame'));
const image = compile(split);
assert.deepEqual(compile(split), image, 'repeated generation must be byte-identical');
const run = instantiate(image);
for (let k = 0; k <= 65535; k++) {
  assert.deepEqual(run(k), k <= 2048 ? [0,k,2048-k,6] : [1,0,0,5]);
}

const {vectors} = JSON.parse(read('../design/fixtures/isa.json'));
const names = new Set();
let valid = 0;
for (const {hex, invalid, k, expected, ticks, id} of vectors) {
  if (invalid) continue; // malformed binary fixtures are checked by the design suite
  const code = decode(Buffer.from(hex, 'hex'));
  for (const [op] of code) names.add(op);
  assert.deepEqual(instantiate(compile(program(code)))(k), [...expected, ticks], id);
  valid++;
}
assert.equal(valid, 16);
assert.equal(names.size, 16);

// Edges 0->4 and 3->6 cross. 5->7 skips the alternate assignment.
const cross = instantiate(compile(program([
  ['br0',0,4], ['const',1,1], ['eq',2,0,1], ['br0',2,6],
  ['const',3,6], ['jmp',7], ['const',3,10], ['ret',0,2,3],
])));
assert.deepEqual(cross(0), [0,0,6,4]);
assert.deepEqual(cross(1), [1,1,6,7]);
assert.deepEqual(cross(2), [2,0,10,6]);

// Both arms have the same destination but distinct UM16 outcome obligations.
const ret = ['ret',0,0,0];
const dense = compile(program([...Array.from({length:63}, (_,i) => ['br0',0,i+1]), ret]));
assert(dense.length < 2048, 'forward code expansion');
assert.deepEqual(instantiate(dense)(0), [0,0,0,64]);
assert.deepEqual(instantiate(dense)(65535), [65535,65535,65535,64]);
assert.throws(() => compile(program([['br0',1,1],ret])), /coverage.dead branch/);
assert.throws(() => compile(program([['jmp',2],ret,ret])), /coverage.dead instruction/);

for (const code of [
  null, [], Array(65).fill(ret), [ret,['ret',16,0,0]], [['ret',0,0]],
  [['mov',1,0,0],ret], [['jmp',0],ret], [['br0',0,2],ret],
  [['const',0,65536],ret], [['shl',0,0,16],ret], [['const',0,1]],
  [['unknown',0,1],ret], [['ret',0,0,-0]], [['ret',0,0,0.5]],
]) assert.throws(() => compile(program(code)));
for (const bad of [null, {}, {...split,extra:1}, {...split,profile:'UM-S'}, {...split,format:'um.program/2'}]) {
  assert.throws(() => compile(bad));
}
const json = JSON.stringify(program([ret]));
for (const bad of [
  '\ufeff'+json, json+'{}', json.replace('{','{"profile":"UM16",'),
  json.replace('{','{"pro\\u0066ile":"UM16",'), json.replace('0,','0e0,'),
  json.replace('0,','0.0,'), json.replace('0,','-0,'), json.replace('0,','[0],'),
]) assert.throws(() => parseProgram(Buffer.from(bad)));
assert.throws(() => parseProgram(Buffer.from([0xff])));
console.log('Wasm example passed: 16 opcodes, 65,536 split inputs, crossing jumps, coverage and malformed controls.');

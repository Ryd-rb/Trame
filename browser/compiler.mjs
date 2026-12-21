// Offline laboratory backend, Node.js 24. This is example code, not tramec.
// The reference oracle checks input coverage and the four returned values.
// It does not check intent, certify final Wasm traces or verify a browser host.
import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {encode, decode, run} from '../design/tools/um16.mjs';

function checkedCode(program) {
  assert(program && Object.getPrototypeOf(program) === Object.prototype, 'Program object required');
  assert.deepEqual(Object.keys(program).sort(), ['code', 'format', 'profile']);
  assert.equal(program.format, 'um.program/1');
  assert.equal(program.profile, 'UM16');
  assert(Array.isArray(program.code) && program.code.length >= 1 && program.code.length <= 64);
  for (const word of program.code) {
    assert(Array.isArray(word) && word.length >= 2 && word.length <= 4, 'instruction tuple');
    assert.equal(typeof word[0], 'string');
    for (const n of word.slice(1)) {
      assert(Number.isSafeInteger(n) && n >= 0 && !Object.is(n, -0), 'unsigned integer operand');
    }
  }
  // The byte round trip checks exact arities, opcode, fields and every edge,
  // including the words following early returns.
  return decode(encode(program.code));
}

// This narrow transport accepts a single Program with arrays and no nested
// objects. It is not a general wire decoder. Pass original bytes to preserve
// lexical checks that cannot be recovered from an already parsed JS object.
export function parseProgram(bytes) {
  assert(bytes instanceof Uint8Array && bytes.length <= 4 * 1024 * 1024, 'input size');
  const text = new TextDecoder('utf-8', {fatal:true, ignoreBOM:true}).decode(bytes);
  let quoted = false, fields = 0, depth = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted && c === '\\') i++;
    else if (c === '"') quoted = !quoted;
    else if (!quoted) {
      if (c === '{' || c === '[') assert(++depth <= 3, 'Program nesting');
      if (c === '}' || c === ']') depth--;
      if (c === ':') fields++;
    }
  }
  // JSON.parse collapses duplicate names, even escaped aliases. Exactly three
  // name/value pairs AND three required distinct keys rules out a duplicate.
  assert.equal(fields, 3, 'expected exactly three Program fields');
  const program = JSON.parse(text, (_key, value, context) => {
    if (typeof value === 'number') assert(/^(0|[1-9][0-9]*)$/.test(context.source), 'integer token');
    return value;
  });
  checkedCode(program);
  return program;
}

function uleb(n) {
  const bytes = [];
  while (n >= 128) {
    bytes.push((n & 127) | 128);
    n >>>= 7;
  }
  return [...bytes, n];
}

function constant(n) {
  // i32.const uses signed LEB128. All constants here are nonnegative.
  const bytes = uleb(n);
  if (bytes.at(-1) & 64) {
    bytes[bytes.length - 1] |= 128;
    bytes.push(0);
  }
  return [0x41, ...bytes];
}

const binary = {
  addw:0x6a, subw:0x6b, mulw:0x6c, ule:0x4d, eq:0x46, ult:0x49,
  and:0x71, or:0x72, xor:0x73, shl:0x74, shr:0x76,
};
const wraps = new Set(['addw', 'subw', 'mulw', 'shl']);
const get = id => [0x20, id];
const set = id => [0x21, id];
const sized = bytes => [...uleb(bytes.length), ...bytes];
const section = (id, bytes) => [id, ...sized(bytes)];

function emit(code) {
  // Parameter 0 doubles as r0. The host checks k in 0..65535 before calling.
  // Sixteen zeroed i32 locals hold r1..r15 and the logical clock.
  const body = [1, 16, 0x7f];
  const ticks = 16;
  // A block ends just before each possible forward destination. At pc the
  // innermost block exits to pc+1, the next to pc+2, and so on. This works
  // for crossing edges too, with one emitted copy of each instruction.
  for (let i = 1; i < code.length; i++) body.push(0x02, 0x40);
  for (const [pc, [op,a,b,c]] of code.entries()) {
    if (pc > 0) body.push(0x0b); // end
    body.push(...get(ticks), ...constant(1), binary.addw, ...set(ticks));
    switch (op) {
      case 'ret': body.push(...get(a), ...get(b), ...get(c), ...get(ticks), 0x0f); break;
      case 'jmp': body.push(0x0c, a-pc-1); break;
      case 'br0': body.push(...get(a), 0x45, 0x0d, b-pc-1); break;
      case 'const': body.push(...constant(b), ...set(a)); break;
      case 'mov': body.push(...get(b), ...set(a)); break;
      default: {
        assert(Object.hasOwn(binary, op));
        const right = op === 'shr' || op === 'shl' ? constant(c) : get(c);
        body.push(...get(b), ...right, binary[op]);
        if (wraps.has(op)) body.push(...constant(65535), binary.and);
        body.push(...set(a));
      }
    }
  }
  body.push(0x0b); // function end
  return Uint8Array.from([
    0, 97, 115, 109, 1, 0, 0, 0,
    ...section(1, [1, 0x60, 1, 0x7f, 4, 0x7f, 0x7f, 0x7f, 0x7f]),
    ...section(3, [1, 0]),
    ...section(7, [1, 3, 114, 117, 110, 0, 0]), // run
    ...section(10, [1, ...sized(body)]),
  ]);
}

export function compile(program) {
  const code = checkedCode(program);
  const bytes = emit(code);
  const wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports.run;
  const reached = new Uint8Array(code.length), arms = new Uint8Array(code.length);
  for (let k = 0; k <= 65535; k++) {
    const {path, branches, result, ticks} = run(code, k);
    for (const pc of path) reached[pc] = 1;
    for (const [pc, edge] of branches) arms[pc] |= edge === 'zero' ? 1 : 2;
    const actual = wasm(k);
    if (actual[0] !== result[0] || actual[1] !== result[1] ||
        actual[2] !== result[2] || actual[3] !== ticks) {
      throw new Error(`Wasm mismatch at k=${k}, expected ${[...result, ticks]}, got ${actual}`);
    }
  }
  for (const [pc, [op]] of code.entries()) {
    assert(reached[pc], `coverage.dead instruction at PC ${pc}`);
    if (op === 'br0') assert.equal(arms[pc], 3, `coverage.dead branch outcome at PC ${pc}`);
  }
  return bytes;
}

if (import.meta.main) {
  const [input, output, ...extra] = process.argv.slice(2);
  assert(input && output && !extra.length, 'node browser/compiler.mjs source.trame new-output.wasm');
  const bytes = compile(parseProgram(readFileSync(input)));
  writeFileSync(output, bytes, {flag:'wx'});
  console.log(`Example only. Wrote ${bytes.length} bytes after 65,536 UM16 comparisons. No release certificate.`);
}
